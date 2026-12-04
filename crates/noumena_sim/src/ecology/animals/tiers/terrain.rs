use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_navigation::{NavigationBounds, NavigationMap};
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, ChunkStore, WorldGen};

use crate::ecology::{EcologyState, animals::FOOD_RADIUS};

/// Derived per-habitat snapshots. Replace with Default on world replacement or to discard caches.
#[derive(Resource, Default)]
pub struct AnimalNavigation(pub(crate) BTreeMap<ChunkCoord, NavigationMap>);

impl AnimalNavigation {
    /// The map prepared for animals in `chunk`, if any.
    pub fn map(&self, chunk: ChunkCoord) -> Option<&NavigationMap> {
        self.0.get(&chunk)
    }

    /// Current domain count and allocated shape/region-label bytes, excluding portals and routes.
    pub fn dense_storage(&self) -> (usize, usize) {
        (
            self.0.len(),
            self.0
                .values()
                .map(NavigationMap::dense_storage_bytes)
                .sum(),
        )
    }
}

pub(crate) type Domains = BTreeMap<ChunkCoord, NavigationBounds>;

/// Origin chunk and a halo wide enough for nearby food and every legal drop/landing.
pub(crate) fn domains(world: &World, t: u64) -> Result<Domains, String> {
    let Some(state) = world.get_resource::<EcologyState>() else {
        return Ok(Domains::new());
    };
    due_domains(state, world.resource::<WorldGen>(), t)
}

/// The navigation domains of animals due at `t`, by origin chunk: what the tick's maps cover, for
/// measuring them against the mod limits.
#[doc(hidden)]
pub fn due_navigation(
    world: &World,
    t: u64,
) -> Result<BTreeMap<ChunkCoord, NavigationBounds>, String> {
    domains(world, t)
}

pub(in crate::ecology) fn due_domains(
    state: &EcologyState,
    generator: &WorldGen,
    t: u64,
) -> Result<Domains, String> {
    let mut domains = Domains::new();
    let Some(habitat) = state.habitat() else {
        return Ok(domains);
    };
    for &(_, id) in state.herd.due.range(..=(t, u64::MAX)) {
        let c = ChunkCoord::of(state.animals()[&id].position);
        if let Entry::Vacant(slot) = domains.entry(c) {
            let origin = c.origin();
            let halo = IVec3::splat(i32::from(FOOD_RADIUS));
            let size = IVec3::new(CHUNK_SIZE_XY, CHUNK_SIZE_XY, CHUNK_SIZE_Z);
            let min = (origin - halo).max(habitat.min.extend(0));
            let max = (origin + size - IVec3::ONE + halo).min(habitat.max.extend(i32::MAX));
            let bounds =
                NavigationBounds::clipped(generator, min, max).map_err(|e| e.to_string())?;
            slot.insert(bounds);
        }
    }
    Ok(domains)
}

/// Must finish on start-of-tick terrain before the first authoritative plant action.
pub(crate) fn prepare(world: &mut World, domains: Domains) -> Result<(), String> {
    if domains.is_empty() {
        return Ok(());
    }
    world.resource_scope(|world, mut maps: Mut<AnimalNavigation>| {
        world.resource_scope(|world, mut store: Mut<ChunkStore>| {
            let generator = world.resource::<WorldGen>();
            for (c, bounds) in domains {
                match maps.0.entry(c) {
                    Entry::Occupied(mut slot) => {
                        slot.get_mut()
                            .refresh(generator, &mut store)
                            .map_err(|e| e.to_string())?;
                    }
                    Entry::Vacant(slot) => {
                        slot.insert(
                            NavigationMap::build(generator, &mut store, bounds)
                                .map_err(|e| e.to_string())?,
                        );
                    }
                }
            }
            Ok(())
        })
    })
}

/// Brings the maps of animals due at `t` up to terrain committed since the tick was prepared, as
/// mods may write it before the animals step. Mods only remove or postpone due animals, and the
/// preparation admitted every chunk a due animal's map covers, so this reads no deferred payload.
pub(crate) fn refresh_due(world: &mut World, t: u64) {
    let Some(state) = world.get_resource::<EcologyState>() else {
        return;
    };
    let due = state.herd.due.range(..=(t, u64::MAX));
    let chunks: BTreeSet<_> = due
        .map(|&(_, id)| ChunkCoord::of(state.animals()[&id].position))
        .collect();
    let prepared = world.contains_resource::<AnimalNavigation>();
    if chunks.is_empty() || !prepared || !world.contains_resource::<ChunkStore>() {
        return;
    }
    world.resource_scope(|world, mut maps: Mut<AnimalNavigation>| {
        world.resource_scope(|world, mut store: Mut<ChunkStore>| {
            let generator = world.resource::<WorldGen>();
            for chunk in chunks {
                if let Some(map) = maps.0.get_mut(&chunk) {
                    map.refresh(generator, &mut store)
                        .expect("admitted as the tick was prepared");
                }
            }
        });
    });
}
