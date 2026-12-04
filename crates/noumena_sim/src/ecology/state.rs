use noumena_core::StateHasher;

use std::collections::BTreeMap;

use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;
use noumena_navigation::SpatialIndex;
use noumena_world::ChunkCoord;

use super::seed::{Habitat, rank};
use super::{BaseSpecies, EcologyConfig};
use noumena_mod_sdk::SpeciesId;

/// IDs are shared across kinds. Zero denotes the initial allocator; issued IDs start at one.
pub type LifeId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plant {
    pub species: SpeciesId,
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
    // Optional derived transport invalidations, excluded from snapshots and simulation hashes.
    pub(super) changes: Option<BTreeMap<ChunkCoord, u16>>,
    // Records created (with their species) or removed since the last drain, once observed.
    // Also excluded from snapshots and hashes.
    pub(super) records: Option<BTreeMap<LifeId, Option<SpeciesId>>>,
    /// The base species' IDs in the registry this ecology runs with.
    pub(super) base: BaseSpecies,
    pub(super) herd: super::animals::Herd,
    pub(super) last_id: LifeId,
    pub(super) habitat: Option<Habitat>,
    pub(super) plants: BTreeMap<LifeId, Plant>,
    pub(super) occupied: BTreeMap<ChunkCoord, BTreeMap<usize, LifeId>>,
    pub(super) batches: BTreeMap<(u64, ChunkCoord), Vec<LifeId>>,
    pub(super) edible: SpatialIndex<LifeId>,
}

impl EcologyState {
    /// An empty ecology running with `base` species IDs.
    pub fn with_base(base: BaseSpecies) -> Self {
        Self {
            base,
            ..Self::default()
        }
    }

    pub fn base(&self) -> BaseSpecies {
        self.base
    }

    /// Start observing projected changes or drain changes since the previous poll.
    pub fn take_visible_changes(&mut self) -> BTreeMap<ChunkCoord, u16> {
        std::mem::take(self.changes.get_or_insert_with(BTreeMap::new))
    }

    /// Start observing records, or drain each record created (with its species) or removed
    /// (`None`) since the previous drain. A record both created and removed drains as removed.
    pub fn take_record_changes(&mut self) -> BTreeMap<LifeId, Option<SpeciesId>> {
        std::mem::take(self.records.get_or_insert_with(BTreeMap::new))
    }

    pub(super) fn logged(&mut self, id: LifeId, species: Option<SpeciesId>) {
        if let Some(log) = &mut self.records {
            log.insert(id, species);
        }
    }

    /// Never issues `last` or any earlier ID: they belong to entities outside the ecology.
    pub fn reserve_through(&mut self, last: LifeId) {
        self.last_id = self.last_id.max(last);
    }

    pub(super) fn changed_at(&mut self, p: IVec3) {
        if let Some(changes) = &mut self.changes {
            *changes.entry(ChunkCoord::of(p)).or_default() |=
                1 << p.z.rem_euclid(noumena_world::CHUNK_SIZE_Z);
        }
    }

    pub fn chunk_inhabited(&self, coord: ChunkCoord) -> bool {
        self.occupied.contains_key(&coord) || self.herd.density.contains_key(&coord)
    }

    pub fn plants_on(
        &self,
        coord: ChunkCoord,
        level: i32,
    ) -> impl Iterator<Item = (LifeId, &Plant)> {
        let side = noumena_world::CHUNK_SIZE_XY as usize;
        let start = level.rem_euclid(noumena_world::CHUNK_SIZE_Z) as usize * side * side;
        self.occupied
            .get(&coord)
            .into_iter()
            .flat_map(move |tiles| tiles.range(start..start + side * side))
            .map(|(_, &id)| (id, &self.plants[&id]))
            .filter(move |(_, p)| p.position.z == level)
    }

    pub fn animals_on(
        &self,
        coord: ChunkCoord,
        level: i32,
    ) -> impl Iterator<Item = (LifeId, &super::Animal)> {
        self.herd
            .index
            .in_chunk(coord)
            .map(|id| (id, &self.herd.records[&id]))
            .filter(move |(_, a)| a.position.z == level)
    }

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

    /// Every rooted plant, by chunk and then by tile: the plants' spatial buckets.
    pub(crate) fn plant_tiles(&self) -> &BTreeMap<ChunkCoord, BTreeMap<usize, LifeId>> {
        &self.occupied
    }

    /// The edible plants' spatial buckets.
    pub(crate) fn edible_buckets(
        &self,
    ) -> &BTreeMap<ChunkCoord, std::collections::BTreeSet<LifeId>> {
        self.edible.buckets()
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
        self.logged(id, Some(plant.species));
        self.changed_at(plant.position);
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
                species: self.base.grass,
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
            crate::hash::life::record(
                h,
                id,
                p.species.0,
                p.position,
                [
                    p.biomass.into(),
                    p.age_ticks.into(),
                    p.growth_remainder.into(),
                    p.last_accounted,
                    p.next_update,
                ],
            );
        }
    }
}
