//! Resolve actual tick inputs before any simulation system can mutate the world.
use std::collections::BTreeSet;

use crate::{
    SimSpeed, ViewChunks,
    ecology::{EcologyConfig, EcologyState},
};
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_world::{ChunkCoord, ChunkStore, LifecyclePolicy, WorldGen, active_set};

/// A required saved payload failed validation. Recovery requires a successful world replacement.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct WorldReadError(pub String);

/// Latches the first storage error and stops pacing; restarting speed cannot clear it.
pub fn record_read_error(world: &mut World, error: impl ToString) {
    if !world.contains_resource::<WorldReadError>() {
        world.insert_resource(WorldReadError(error.to_string()));
    }
    world.insert_resource(SimSpeed::Paused);
}

fn halo(c: ChunkCoord, r: i32) -> impl Iterator<Item = ChunkCoord> {
    (-r..=r).flat_map(move |z| {
        (-r..=r).flat_map(move |y| (-r..=r).map(move |x| ChunkCoord(c.0 + IVec3::new(x, y, z))))
    })
}

/// Possible awake coordinates *after* this tick's transfers. A changed tile is a source or its
/// lower/horizontal neighbor. The two-tile wake radius stays within one chunk of the source
/// along each axis. set_tile also wakes every face of the destination chunk, which can reach
/// one additional chunk directly outward on the five possible transfer faces.
fn possible_wakes(awake: &BTreeSet<ChunkCoord>, extent: IVec3) -> BTreeSet<ChunkCoord> {
    const DESTINATIONS: [IVec3; 5] = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::NEG_Z];
    awake
        .iter()
        .flat_map(|&c| halo(c, 1).chain(DESTINATIONS.map(|d| ChunkCoord(c.0 + 2 * d))))
        .filter(|c| c.0.cmpge(IVec3::ZERO).all() && c.0.cmplt(extent).all())
        .collect()
}

pub(crate) fn prepare_tick(world: &mut World, next_tick: u64) -> Result<(), String> {
    if let Some(error) = world.get_resource::<WorldReadError>() {
        return Err(error.0.clone());
    }
    let Some(store) = world.get_resource::<ChunkStore>() else {
        return Ok(());
    };
    // Generated, internally encoded, and already validated immutable bytes cannot fail decode.
    if store.pending_chunks() == 0 && store.unchecked_compressed().is_empty() {
        return Ok(());
    }
    let plants = world
        .get_resource::<EcologyState>()
        .map(|s| s.plant_required_chunks(next_tick, world.resource::<EcologyConfig>()))
        .unwrap_or_default();
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let extent = generator.config.chunk_extent();
        let awake = store.unsettled();
        if store.pending_chunks() > 0 {
            // Established deferred admission halo. Lifecycle-only Deferred entries need metadata.
            let liquid = awake
                .iter()
                .flat_map(|&c| halo(c, 2))
                .filter(|c| c.0.cmpge(IVec3::ZERO).all() && c.0.cmplt(extent).all());
            store
                .prepare_chunks(liquid.chain(plants.iter().copied()))
                .map_err(|e| e.to_string())?;
        }
        if !store.unchecked_compressed().is_empty() {
            let wakes = possible_wakes(&awake, extent);
            let mut active = active_set(
                &world.resource::<ViewChunks>().0,
                &wakes,
                world.resource::<LifecyclePolicy>(),
                generator,
            );
            active.extend(plants);
            store
                .validate_compressed(&active)
                .map_err(|(c, e)| format!("chunk {c:?}: {e}"))?;
        }
        Ok(())
    })
}
