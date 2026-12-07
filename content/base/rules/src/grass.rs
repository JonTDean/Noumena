use crate::profile::GrassProfile;
use noumena_mod_sdk::{Coord, SpeciesId, schema::Plant};

impl GrassProfile {
    /// A founder drawn from the configured habitat sites, with age and biomass from this profile.
    pub fn founder(
        &self,
        species: SpeciesId,
        position: Coord,
        seed: u64,
        phase: u64,
        tick: u64,
    ) -> Plant {
        let mut plant =
            self.offspring(species, position, tick, self.deadline(position, seed, tick));
        plant.age_ticks = (phase % (u64::from(self.lifespan.get()) / 2 + 1)) as u32;
        plant.biomass = self.mature_biomass.get().div_ceil(2);
        plant
    }

    pub fn offspring(
        &self,
        species: SpeciesId,
        position: Coord,
        tick: u64,
        next_update: u64,
    ) -> Plant {
        Plant {
            species,
            position,
            biomass: self.offspring_biomass,
            age_ticks: 0,
            growth_remainder: 0,
            last_accounted: tick,
            next_update,
        }
    }

    /// Grow up to maturity. At maturity no growth credit accrues for a future bite.
    pub fn account(&self, plant: &mut Plant, tick: u64) {
        let elapsed = tick - plant.last_accounted;
        plant.age_ticks = plant
            .age_ticks
            .saturating_add(u32::try_from(elapsed).unwrap_or(u32::MAX));
        let credit = elapsed.saturating_add(u64::from(plant.growth_remainder));
        let cost = u64::from(self.growth_ticks.get());
        let cap = self.mature_biomass.get();
        plant.biomass =
            (u64::from(plant.biomass).saturating_add(credit / cost)).min(u64::from(cap)) as u16;
        plant.growth_remainder = if plant.biomass == cap {
            0
        } else {
            (credit % cost) as u16
        };
        plant.last_accounted = tick;
    }

    pub fn consume(&self, plant: &mut Plant, requested: u16, tick: u64) -> u16 {
        if requested == 0
            || plant.biomass == 0
            || !(plant.last_accounted..=plant.next_update).contains(&tick)
        {
            return 0;
        }
        self.account(plant, tick);
        let eaten = requested.min(plant.biomass);
        plant.biomass -= eaten;
        eaten
    }
}
