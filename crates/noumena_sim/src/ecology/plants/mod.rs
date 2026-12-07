mod edit;
use super::{EcologyConfig, EcologyState, LifeId, Plant};
use noumena_world::ChunkCoord;

impl From<Plant> for noumena_mod_sdk::schema::Plant {
    fn from(p: Plant) -> Self {
        Self {
            species: p.species,
            position: noumena_mod_sdk::Coord {
                x: p.position.x,
                y: p.position.y,
                z: p.position.z,
            },
            biomass: p.biomass,
            age_ticks: p.age_ticks,
            growth_remainder: p.growth_remainder,
            last_accounted: p.last_accounted,
            next_update: p.next_update,
        }
    }
}
impl EcologyState {
    pub(crate) fn due_plant_ids(&self, through: u64) -> impl Iterator<Item = LifeId> + '_ {
        let end = (through, ChunkCoord(bevy_math::IVec3::MAX));
        self.batches
            .range(..=end)
            .flat_map(|(_, batch)| batch.iter().copied())
    }

    /// Apply a direct base grass grazing edit using the same profile method as the public rule.
    pub fn consume(&mut self, id: LifeId, requested: u16, t: u64, config: &EcologyConfig) -> u16 {
        let Some(p) = self.plants.get_mut(&id) else {
            return 0;
        };
        let mut updated = (*p).into();
        let eaten = super::seed::profiles::grass(config).consume(&mut updated, requested, t);
        if eaten != 0 {
            p.biomass = updated.biomass;
            p.age_ticks = updated.age_ticks;
            p.last_accounted = updated.last_accounted;
            p.growth_remainder = updated.growth_remainder;
            if p.biomass == 0 {
                self.edible.remove(id);
            }
            let position = p.position;
            self.changed_at(position);
        }
        eaten
    }
    fn remove_plant(&mut self, id: LifeId, chunk: ChunkCoord) {
        let plant = self.plants.remove(&id).expect("due plant");
        self.logged(id, None);
        self.changed_at(plant.position);
        self.edible.remove(id);
        let sites = self.occupied.get_mut(&chunk).expect("inhabited chunk");
        sites.remove(&ChunkCoord::local_index(plant.position));
        if sites.is_empty() {
            self.occupied.remove(&chunk);
        }
    }
}
