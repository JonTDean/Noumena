pub(crate) mod tiers;
use super::{EcologyState, LifeId, seed::rank};
use bevy_math::IVec3;
use noumena_core::StateHasher;
use noumena_mod_sdk::SpeciesId;
use noumena_navigation::SpatialIndex;
use noumena_world::ChunkCoord;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimalActivity {
    #[default]
    Wandering,
    Seeking(LifeId),
    Resting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animal {
    pub species: SpeciesId,
    pub position: IVec3,
    /// Needs are measured in awake or unfed simulation ticks.
    pub hunger: u32,
    pub fatigue: u32,
    pub age_ticks: u32,
    pub reproduce_after: u64,
    pub activity: AnimalActivity,
    pub last_accounted: u64,
    pub next_update: u64,
}

impl Animal {
    #[cfg(test)]
    pub(super) fn founder(seed: u64, position: IVec3, t: u64, species: SpeciesId) -> Self {
        Self::from_profile(
            &super::seed::profiles::default_grazer(),
            seed,
            position,
            t,
            species,
        )
    }

    pub(in crate::ecology) fn from_profile(
        profile: &noumena_base_rules::profile::GrazerProfile,
        seed: u64,
        position: IVec3,
        t: u64,
        species: SpeciesId,
    ) -> Self {
        let phase = rank(b"grazer-founder", seed, position);
        let p = noumena_mod_sdk::Coord {
            x: position.x,
            y: position.y,
            z: position.z,
        };
        let a = profile.founder(species, p, phase, t);
        Self {
            species,
            position,
            hunger: a.hunger,
            fatigue: a.fatigue,
            age_ticks: a.age_ticks,
            reproduce_after: a.reproduce_after,
            activity: AnimalActivity::Wandering,
            last_accounted: a.last_accounted,
            next_update: a.next_update,
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Herd {
    pub(super) seeded: bool,
    pub(super) records: BTreeMap<LifeId, Animal>,
    pub(super) due: BTreeSet<(u64, LifeId)>,
    pub(super) index: SpatialIndex<LifeId>,
    pub(super) density: BTreeMap<ChunkCoord, usize>,
}

impl Herd {
    pub(super) fn leave(&mut self, c: ChunkCoord) {
        let count = self.density.get_mut(&c).expect("inhabited chunk");
        *count -= 1;
        if *count == 0 {
            self.density.remove(&c);
        }
    }
}

impl Herd {
    pub(super) fn insert(&mut self, id: LifeId, animal: Animal) {
        self.index.insert(id, animal.position);
        *self
            .density
            .entry(ChunkCoord::of(animal.position))
            .or_default() += 1;
        self.due.insert((animal.next_update, id));
        self.records.insert(id, animal);
    }

    pub(super) fn write_hash(&self, h: &mut StateHasher) {
        h.write_u64(self.seeded.into());
        h.write_u64(self.records.len() as u64);
        for (&id, a) in &self.records {
            crate::hash::life::record(
                h,
                id,
                a.species.0,
                a.position,
                [
                    a.age_ticks.into(),
                    a.hunger.into(),
                    a.fatigue.into(),
                    a.reproduce_after,
                    a.last_accounted,
                    a.next_update,
                ],
            );
            match a.activity {
                AnimalActivity::Wandering => h.write_bytes(&[0]),
                AnimalActivity::Seeking(id) => {
                    h.write_bytes(&[1]);
                    h.write_u64(id);
                }
                AnimalActivity::Resting => h.write_bytes(&[2]),
            }
        }
    }
}

impl EcologyState {
    pub fn animals(&self) -> &BTreeMap<LifeId, Animal> {
        &self.herd.records
    }

    pub(super) fn add_animal(&mut self, id: LifeId, animal: Animal) {
        self.logged(id, Some(animal.species));
        self.herd.insert(id, animal);
    }

    /// Removes a live animal from every index, its deadline included.
    pub(super) fn remove_animal(&mut self, id: LifeId) {
        let animal = self.herd.records.remove(&id).expect("a live animal");
        self.herd.due.remove(&(animal.next_update, id));
        self.changed_at(animal.position);
        self.herd.index.remove(id);
        self.herd.leave(ChunkCoord::of(animal.position));
        self.logged(id, None);
    }

    pub fn nearby_animals(&self, position: IVec3, radius: u32) -> Vec<LifeId> {
        self.herd.index.near(position, radius)
    }

    pub(crate) fn due_animal_ids(&self, through: u64) -> impl Iterator<Item = LifeId> + '_ {
        self.herd
            .due
            .range(..=(through, LifeId::MAX))
            .map(|&(_, id)| id)
    }

    /// The animals' spatial buckets.
    pub(crate) fn animal_buckets(&self) -> &BTreeMap<ChunkCoord, BTreeSet<LifeId>> {
        self.herd.index.buckets()
    }
    /// (rooted plants, living animals)
    pub fn population_counts(&self) -> (usize, usize) {
        (self.plants.len(), self.herd.records.len())
    }
    pub fn animals_seeded(&self) -> bool {
        self.herd.seeded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_log_drains_each_birth_and_death_once_observed() {
        let mut state = EcologyState::default();
        let grazer = Animal::founder(0, IVec3::ZERO, 0, SpeciesId(14));
        state.add_animal(1, grazer);
        assert!(
            state.take_record_changes().is_empty(),
            "unobserved until drained"
        );
        state.add_animal(2, grazer);
        state.remove_animal(1);
        // Born and dead between drains, it drains as removed.
        state.add_animal(3, grazer);
        state.remove_animal(3);
        let drained = state.take_record_changes();
        let expected = [(1, None), (2, Some(SpeciesId(14))), (3, None)];
        assert_eq!(drained, BTreeMap::from(expected));
        assert!(state.take_record_changes().is_empty());
        assert_eq!(state.herd.density[&ChunkCoord::of(IVec3::ZERO)], 1);
        assert!(state.animals().keys().eq([&2]));
        assert!(
            state.herd.due.iter().all(|&(_, id)| id == 2),
            "no stale deadline"
        );
    }
}
