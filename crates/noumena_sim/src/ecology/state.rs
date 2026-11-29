use noumena_core::StateHasher;

use std::collections::BTreeMap;

use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;
use noumena_navigation::SpatialIndex;
use noumena_world::ChunkCoord;

use super::EcologyConfig;
use super::seed::{Habitat, rank};

/// IDs are shared across kinds. Zero denotes the initial allocator; issued IDs start at one.
pub type LifeId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PlantSpecies {
    MeadowGrass = 0,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plant {
    pub species: PlantSpecies,
    pub position: IVec3,
    pub biomass: u16,
    pub age_ticks: u32,
    /// Unspent ticks toward the next unit of edible biomass.
    pub growth_remainder: u16,
    pub last_accounted: u64,
    pub next_update: u64,
}

#[derive(Resource, Debug, Default)]
pub struct EcologyState {
    pub(super) herd: super::animals::Herd,
    pub(super) last_id: LifeId,
    pub(super) habitat: Option<Habitat>,
    pub(super) plants: BTreeMap<LifeId, Plant>,
    pub(super) occupied: BTreeMap<ChunkCoord, BTreeMap<usize, LifeId>>,
    pub(super) batches: BTreeMap<(u64, ChunkCoord), Vec<LifeId>>,
    pub(super) edible: SpatialIndex<LifeId>,
}

impl EcologyState {
    pub fn last_id(&self) -> LifeId {
        self.last_id
    }
    pub fn habitat(&self) -> Option<Habitat> {
        self.habitat
    }
    pub fn plants(&self) -> &BTreeMap<LifeId, Plant> {
        &self.plants
    }
    pub fn nearby_edible(&self, position: IVec3, radius: u32) -> Vec<LifeId> {
        self.edible.near(position, radius)
    }

    /// Reserve a single new ID. Never reuses dead IDs or wraps at exhaustion.
    pub(super) fn allocate(&mut self) -> Result<LifeId, &'static str> {
        self.last_id = self.last_id.checked_add(1).ok_or("ecology IDs exhausted")?;
        Ok(self.last_id)
    }

    pub(super) fn add_plant(&mut self, plant: Plant) -> Result<LifeId, &'static str> {
        let id = self.allocate()?;
        self.insert_plant(id, plant);
        Ok(id)
    }

    pub(super) fn insert_plant(&mut self, id: LifeId, plant: Plant) {
        if plant.biomass > 0 {
            self.edible.insert(id, plant.position);
        }
        self.batches
            .entry((plant.next_update, ChunkCoord::of(plant.position)))
            .or_default()
            .push(id);
        self.occupied
            .entry(ChunkCoord::of(plant.position))
            .or_default()
            .insert(ChunkCoord::local_index(plant.position), id);
        self.plants.insert(id, plant);
    }

    pub(super) fn establish(
        &mut self,
        habitat: Habitat,
        sites: &[IVec3],
        seed: u64,
        config: &EcologyConfig,
        t: u64,
    ) -> Result<(), &'static str> {
        self.last_id
            .checked_add(sites.len() as u64)
            .ok_or("ecology IDs exhausted")?;
        for &position in sites {
            let age_ticks = (rank(b"founder-age", seed, position)
                % (u64::from(config.lifespan.get()) / 2 + 1)) as u32;
            self.add_plant(Plant {
                species: PlantSpecies::MeadowGrass,
                position,
                age_ticks,
                biomass: config.mature_biomass.get().div_ceil(2),
                growth_remainder: 0,
                last_accounted: t,
                next_update: deadline(position, seed, config, t),
            })?;
        }
        self.habitat = Some(habitat);
        Ok(())
    }
}

/// Chunk-aligned absolute deadline strictly after t unless already at the terminal tick.
pub(super) fn deadline(position: IVec3, seed: u64, config: &EcologyConfig, t: u64) -> u64 {
    let period = u64::from(config.plant_interval.get());
    let phase = rank(b"plant-batch", seed, ChunkCoord::of(position).0) % period;
    t.saturating_add(1 + (phase + period - t % period) % period)
}
impl EcologyState {
    pub(in crate::ecology) fn write_hash(&self, h: &mut StateHasher) {
        self.herd.write_hash(h);
        h.write_u64(self.last_id);
        h.write_u64(u64::from(self.habitat.is_some()));
        if let Some(b) = self.habitat {
            for v in [b.min.x, b.min.y, b.max.x, b.max.y] {
                h.write_bytes(&v.to_le_bytes());
            }
        }
        h.write_u64(self.plants.len() as u64);
        for (&id, p) in &self.plants {
            h.write_u64(id);
            h.write_bytes(&[p.species as u8]);
            for v in p.position.to_array() {
                h.write_bytes(&v.to_le_bytes());
            }
            h.write_u64(p.biomass.into());
            h.write_u64(p.age_ticks.into());
            h.write_u64(p.growth_remainder.into());
            h.write_u64(p.last_accounted);
            h.write_u64(p.next_update);
        }
    }
}
