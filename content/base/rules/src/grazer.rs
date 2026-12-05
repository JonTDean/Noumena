use crate::profile::GrazerProfile;
use noumena_mod_sdk::{
    Coord, SpeciesId,
    schema::{Activity, Animal},
};

impl GrazerProfile {
    pub fn founder(&self, species: SpeciesId, position: Coord, phase: u64, tick: u64) -> Animal {
        let delay = u64::from(self.founder_reproduction_minimum)
            + phase % u64::from(self.founder_reproduction_period.get());
        Animal {
            species,
            position,
            hunger: self.founder_hunger,
            fatigue: 0,
            age_ticks: (phase % u64::from(self.founder_age_period.get())) as u32,
            reproduce_after: tick.saturating_add(delay),
            activity: Activity::Wandering,
            last_accounted: tick,
            next_update: tick.saturating_add(1 + phase % u64::from(self.background_interval.get())),
        }
    }

    pub fn account(&self, animal: &mut Animal, tick: u64) {
        let elapsed = u32::try_from(tick - animal.last_accounted).unwrap_or(u32::MAX);
        animal.age_ticks = animal.age_ticks.saturating_add(elapsed);
        animal.hunger = animal.hunger.saturating_add(elapsed);
        animal.fatigue = if animal.activity == Activity::Resting {
            animal
                .fatigue
                .saturating_sub(elapsed.saturating_mul(self.rest_recovery_rate.get()))
        } else {
            animal.fatigue.saturating_add(elapsed)
        };
        animal.last_accounted = tick;
    }

    pub fn dead(&self, animal: &Animal) -> bool {
        animal.age_ticks >= self.lifespan.get() || animal.hunger >= self.starvation_hunger.get()
    }

    pub fn resting(&self, animal: &mut Animal) -> bool {
        if animal.fatigue >= self.rest_fatigue.get()
            || (animal.activity == Activity::Resting && animal.fatigue > 0)
        {
            animal.activity = Activity::Resting;
            true
        } else {
            if animal.activity == Activity::Resting {
                animal.activity = Activity::Wandering;
            }
            false
        }
    }

    pub fn bite(&self, animal: &Animal) -> u16 {
        animal
            .hunger
            .div_ceil(self.hunger_per_biomass.get())
            .min(u32::from(self.meal_maximum.get())) as u16
    }

    pub fn feed(&self, animal: &mut Animal, eaten: u16) {
        animal.hunger = animal
            .hunger
            .saturating_sub(u32::from(eaten).saturating_mul(self.hunger_per_biomass.get()));
    }

    pub fn can_breed(&self, animal: &Animal, eaten: u16, tick: u64) -> bool {
        eaten >= self.reproduction_meal
            && animal.age_ticks >= self.reproduction_age
            && animal.hunger <= self.reproduction_hunger_maximum
            && animal.fatigue <= self.reproduction_fatigue_maximum
            && tick >= animal.reproduce_after
    }

    pub fn breed(&self, parent: &mut Animal, tick: u64) -> Animal {
        parent.hunger = parent.hunger.saturating_add(self.reproduction_hunger_cost);
        parent.reproduce_after = tick.saturating_add(u64::from(self.reproduction_interval));
        Animal {
            species: parent.species,
            position: parent.position,
            hunger: self.offspring_hunger,
            fatigue: 0,
            age_ticks: 0,
            reproduce_after: parent.reproduce_after,
            activity: Activity::Wandering,
            last_accounted: tick,
            next_update: parent.next_update,
        }
    }

    pub fn deadline(&self, tick: u64, active: bool) -> u64 {
        let interval = if active {
            self.active_interval
        } else {
            self.background_interval
        };
        tick.saturating_add(u64::from(interval.get()))
    }
}
