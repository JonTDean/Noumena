//! Sleeping chunks: a chunk with nothing changing within reach for [`SETTLE_AFTER`] liquid ticks is
//! marked settled and skipped until a change nearby wakes it. Since a tile's moves depend only on
//! tiles within reach, a settled chunk could not have moved anything, so sleeping never changes the
//! simulation's result. Sleep state is derived and outside the state hash. A save keeps the counters for exact continuation.

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::Resource;
use noumena_world::{ChunkCoord, ChunkStore};

/// Quiet liquid ticks before a chunk is marked settled.
pub const SETTLE_AFTER: u16 = 10;

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct LiquidState {
    /// Consecutive quiet liquid ticks of each unsettled chunk.
    pub quiet_ticks: BTreeMap<ChunkCoord, u16>,
}

/// Counts quiet ticks for the chunks that were simulated, settling those quiet long enough.
pub(crate) fn update(
    state: &mut LiquidState,
    store: &mut ChunkStore,
    simulated: &[ChunkCoord],
    touched: &BTreeSet<ChunkCoord>,
) {
    let simulated: BTreeSet<ChunkCoord> = simulated.iter().copied().collect();
    state
        .quiet_ticks
        .retain(|coord, _| simulated.contains(coord) && !touched.contains(coord));
    for coord in simulated.difference(touched) {
        let quiet = state.quiet_ticks.entry(*coord).or_default();
        *quiet += 1;
        if *quiet >= SETTLE_AFTER {
            store.settle(*coord);
            state.quiet_ticks.remove(coord);
        }
    }
}
