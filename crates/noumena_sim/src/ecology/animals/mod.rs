pub(crate) mod tiers;
use super::{EcologyConfig, EcologyState, LifeId, SeedPlan, SeedReport, seed::rank};
mod forage;
pub(super) mod schedule;
use bevy_math::IVec3;
use noumena_core::StateHasher;
use noumena_navigation::SpatialIndex;
use noumena_world::{ChunkCoord, ChunkStore, MaterialRegistry, WorldGen};
use std::collections::{BTreeMap, BTreeSet};

/// Food candidate radius in tiles; navigation snapshots cover it on every axis.
pub(super) const FOOD_RADIUS: u8 = 8;
pub(super) const FORAGE_HUNGER: u32 = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AnimalSpecies {
    MeadowGrazer = 0,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimalActivity {
    #[default]
    Wandering,
    Seeking(LifeId),
    Resting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animal {
    pub species: AnimalSpecies,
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
    pub(super) fn founder(seed: u64, position: IVec3, t: u64) -> Self {
        let phase = rank(b"grazer-founder", seed, position);
        Self {
            species: AnimalSpecies::MeadowGrazer,
            position,
            hunger: 128,
            fatigue: 0,
            age_ticks: (phase % 2048) as u32,
            reproduce_after: t.saturating_add(512 + phase % 512),
            activity: AnimalActivity::Wandering,
            last_accounted: t,
            next_update: t.saturating_add(1 + phase % 64),
        }
    }

    pub(super) fn tier_deadline(t: u64, active: bool) -> u64 {
        t.saturating_add(if active { 4 } else { 64 })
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
            h.write_u64(id);
            h.write_bytes(&[a.species as u8]);
            for v in a.position.to_array() {
                h.write_bytes(&v.to_le_bytes());
            }
            for n in [
                a.age_ticks.into(),
                a.hunger.into(),
                a.fatigue.into(),
                a.reproduce_after,
                a.last_accounted,
                a.next_update,
            ] {
                h.write_u64(n);
            }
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
    pub fn nearby_animals(&self, position: IVec3, radius: u32) -> Vec<LifeId> {
        self.herd.index.near(position, radius)
    }
    /// (rooted plants, living animals)
    pub fn population_counts(&self) -> (usize, usize) {
        (self.plants.len(), self.herd.records.len())
    }
    pub fn animals_seeded(&self) -> bool {
        self.herd.seeded
    }
}

/// Explicit fresh-world operation after establishing the plant habitat. Empty or extinct herds
/// retain their seeded marker. The bounded surface plan completes before any ID is issued.
pub fn seed_animals(
    generator: &WorldGen,
    store: &mut ChunkStore,
    registry: &MaterialRegistry,
    config: &EcologyConfig,
    state: &mut EcologyState,
    t: u64,
) -> Result<SeedReport, String> {
    if state.animals_seeded() {
        return Err("animals already seeded".into());
    }
    let plan = SeedPlan::new(generator, config.habitat_side)?;
    if state.habitat() != Some(plan.habitat) {
        return Err("animal founders require established habitat".into());
    }
    let sites = plan
        .species_sites(
            store,
            registry,
            config.initial_animals,
            config.animals_per_chunk,
            b"grazer-site",
        )
        .map_err(|e| e.to_string())?;
    let placed = sites.len() as u32;
    state
        .last_id()
        .checked_add(u64::from(placed))
        .ok_or("ecology IDs exhausted")?;
    for position in sites {
        let id = state.allocate()?;
        state.changed_at(position);
        state
            .herd
            .insert(id, Animal::founder(generator.seed, position, t));
    }
    state.herd.seeded = true;
    Ok(SeedReport {
        requested: config.initial_animals,
        placed,
    })
}
