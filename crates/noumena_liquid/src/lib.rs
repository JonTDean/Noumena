//! Noumena's liquids: water as staged, volume-conserving transfers over the chunks whose liquids may
//! still move. Each tick plans every transfer from a snapshot, then applies them all; chunks with
//! nothing moving nearby fall asleep. Depends only on non-rendering Bevy crates.

mod apply;
mod plan;
mod sleep;

use bevy_app::{App, Plugin};
use bevy_ecs::prelude::*;
use noumena_sim::{SimTickSchedule, WorldSet};
use noumena_world::{CHUNK_TILES, Chunk, ChunkCoord, ChunkStore, LiquidKind, WorldGen};

pub use apply::{ApplySummary, apply};
pub use plan::{MAX_DEPTH, Transfer, plan};
pub use sleep::{LiquidState, SETTLE_AFTER};

/// Runs liquids every tick in [`WorldSet::Liquids`]. Needs `noumena_sim::WorldPlugin`.
pub struct LiquidPlugin;

impl Plugin for LiquidPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LiquidState>()
            .add_systems(SimTickSchedule, step_liquids.in_set(WorldSet::Liquids));
    }
}

/// One liquid tick over every unsettled chunk: plan, apply, then update sleep.
pub fn step(store: &mut ChunkStore, world_gen: &WorldGen, state: &mut LiquidState) -> ApplySummary {
    let chunks: Vec<ChunkCoord> = store.unsettled().into_iter().collect();
    let transfers = plan(store, world_gen, &chunks);
    let summary = apply(store, world_gen, &transfers);
    sleep::update(state, store, &chunks, &summary.touched);
    summary
}

/// [`step`] as an exclusive system.
pub fn step_liquids(world: &mut World) {
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        world.resource_scope(|world, mut state: Mut<LiquidState>| {
            step(&mut store, world.resource::<WorldGen>(), &mut state);
        });
    });
}

/// Units of water in `region`'s chunks, for tests and the perf harness.
pub fn total_water(store: &mut ChunkStore, world_gen: &WorldGen, region: &[ChunkCoord]) -> u64 {
    let depth = |tile: &noumena_world::Tile| match tile.liquid_kind() {
        LiquidKind::Water => u64::from(tile.liquid_depth()),
        _ => 0,
    };
    region
        .iter()
        .map(|coord| match store.chunk(world_gen, *coord) {
            Chunk::Uniform(tile) => depth(tile) * CHUNK_TILES as u64,
            Chunk::Dense(tiles) => tiles.iter().map(depth).sum(),
            Chunk::Compressed(_) | Chunk::Deferred(_) => {
                unreachable!("store.chunk resolves and decompresses")
            }
        })
        .sum()
}
