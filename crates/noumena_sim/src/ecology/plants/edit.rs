//! Record edits made from outside the ecology's own rules, for plants and animals alike: a
//! withdrawn record leaves every index it is in, and a placed one joins each, so the ecology's
//! rules meet it as they meet their own, and clients see it as they see theirs. Callers check
//! positions, deadlines and tile vacancy first.
use super::super::{Animal, EcologyState, LifeId, Plant};
use bevy_math::IVec3;
use noumena_world::ChunkCoord;

impl EcologyState {
    /// The plant rooted at `position`, if any.
    pub(crate) fn plant_on(&self, position: IVec3) -> Option<LifeId> {
        let sites = self.occupied.get(&ChunkCoord::of(position))?;
        sites.get(&ChunkCoord::local_index(position)).copied()
    }

    /// Takes the plant or animal `id` out of every index, its deadline included. Returns
    /// whether there was one.
    pub(crate) fn withdraw(&mut self, id: LifeId) -> bool {
        if let Some(plant) = self.plants.get(&id) {
            let key = (plant.next_update, ChunkCoord::of(plant.position));
            let batch = self
                .batches
                .get_mut(&key)
                .expect("a plant's deadline batch");
            batch.retain(|&other| other != id);
            if batch.is_empty() {
                self.batches.remove(&key);
            }
            self.remove_plant(id, key.1);
            return true;
        }
        let animal = self.animals().contains_key(&id);
        if animal {
            self.remove_animal(id);
        }
        animal
    }

    /// Roots `plant` as `id`, which holds no record, on a vacant tile.
    pub(crate) fn place_plant(&mut self, id: LifeId, plant: Plant) {
        debug_assert!(self.plant_on(plant.position).is_none(), "a vacant tile");
        debug_assert!(!self.animals().contains_key(&id), "a free ID");
        self.insert_plant(id, plant);
    }

    /// Adds `animal` as `id`, which holds no record.
    pub(crate) fn place_animal(&mut self, id: LifeId, animal: Animal) {
        debug_assert!(!self.plants.contains_key(&id), "a free ID");
        self.changed_at(animal.position);
        self.add_animal(id, animal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noumena_mod_sdk::SpeciesId;
    use std::collections::BTreeMap;

    fn plant(x: i32) -> Plant {
        let (species, position) = (SpeciesId(3), IVec3::new(x, 4, 0));
        let (biomass, age_ticks, growth_remainder, last_accounted, next_update) = (2, 0, 0, 0, 5);
        Plant {
            species,
            position,
            biomass,
            age_ticks,
            growth_remainder,
            last_accounted,
            next_update,
        }
    }

    #[test]
    fn withdrawn_records_leave_every_index_and_placed_ones_join_each() {
        let mut state = EcologyState::default();
        state.take_record_changes();
        let (first, second) = (plant(3), plant(5));
        let batch = (5, ChunkCoord::of(first.position));
        state.place_plant(1, first);
        state.place_plant(2, second);
        assert_eq!(state.plant_on(first.position), Some(1));
        assert_eq!(state.batches[&batch], [1, 2]);
        assert_eq!(state.nearby_edible(first.position, 0), [1]);
        assert!(state.withdraw(1));
        assert_eq!(state.plant_on(first.position), None);
        assert_eq!(state.batches[&batch], [2], "no stale deadline");
        assert!(state.nearby_edible(first.position, 0).is_empty());
        assert!(state.withdraw(2));
        assert!(state.batches.is_empty() && state.occupied.is_empty());
        let grazer = Animal::founder(0, IVec3::new(40, 0, 17), 0, SpeciesId(4));
        state.take_visible_changes();
        state.place_animal(3, grazer);
        let seen = BTreeMap::from([(ChunkCoord(IVec3::new(1, 0, 1)), 1 << 1)]);
        assert_eq!(state.take_visible_changes(), seen, "clients see it");
        assert!(state.withdraw(3) && state.animals().is_empty() && state.herd.due.is_empty());
        assert!(!state.withdraw(4), "nothing to withdraw");
        let gone = BTreeMap::from([(1, None), (2, None), (3, None)]);
        assert_eq!(state.take_record_changes(), gone);
    }
}
