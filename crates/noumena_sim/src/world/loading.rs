//! Resolve actual tick inputs before any simulation system can mutate the world.
use crate::SimSpeed;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_world::{ChunkCoord, ChunkStore, WorldGen};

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

pub(crate) fn prepare_tick(world: &mut World, next_tick: u64) -> Result<(), String> {
    if let Some(error) = world.get_resource::<WorldReadError>() {
        return Err(error.0.clone());
    }
    let Some(store) = world.get_resource::<ChunkStore>() else {
        return Ok(());
    };
    let plants = world
        .get_resource::<crate::ecology::EcologyState>()
        .map(|s| {
            s.plant_required_chunks(next_tick, world.resource::<crate::ecology::EcologyConfig>())
        })
        .unwrap_or_default();
    if store.pending_chunks() == 0 && plants.is_empty() {
        return Ok(());
    }
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        if store.pending_chunks() > 0 {
            let extent = generator.config.chunk_extent();
            let awake = store.unsettled();
            // The planner reads only sources and immediate neighbors. This conservative halo
            // also covers destination writes. Wake/lifecycle bookkeeping does not read payloads.
            let needed = awake
                .into_iter()
                .flat_map(|coord| {
                    (-2..=2).flat_map(move |z| {
                        (-2..=2).flat_map(move |y| {
                            (-2..=2).map(move |x| ChunkCoord(coord.0 + IVec3::new(x, y, z)))
                        })
                    })
                })
                .filter(|coord| coord.0.cmpge(IVec3::ZERO).all() && coord.0.cmplt(extent).all());
            store
                .prepare_chunks(needed.chain(plants.iter().copied()))
                .map_err(|e| e.to_string())?;
        }
        // Compressed replacements are fallible too. Finish decoding before any system changes state.
        for c in plants {
            store.try_chunk(generator, c).map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}
