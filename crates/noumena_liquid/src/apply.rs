//! Applying a planned tick. Every transfer's amounts were fixed against the start-of-tick snapshot,
//! so the result is each tile's depth plus its net inflow, whatever order transfers are summed in.

use std::collections::{BTreeMap, BTreeSet};

use bevy_math::IVec3;
use noumena_world::{ChunkCoord, ChunkStore, LiquidKind, WorldGen};

use crate::plan::{MAX_DEPTH, Transfer, key};

/// What one tick moved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplySummary {
    /// Units of water moved, counting each transfer once.
    pub moved: u32,
    /// Chunks within reach of a changed tile; they were woken and are not quiet this tick.
    pub touched: BTreeSet<ChunkCoord>,
}

/// How far a change reaches: a source's moves depend on tiles up to two away (its neighbours and the
/// other sources competing for them).
const REACH: i32 = 2;

/// The chunks within [`REACH`] of `pos`.
fn chunks_near(pos: IVec3) -> BTreeSet<ChunkCoord> {
    let mut near = BTreeSet::new();
    for dz in [-REACH, REACH] {
        for dy in [-REACH, REACH] {
            for dx in [-REACH, REACH] {
                near.insert(ChunkCoord::of(pos + IVec3::new(dx, dy, dz)));
            }
        }
    }
    near
}

/// Applies `transfers` through [`ChunkStore::set_tile`], leaving reservoir tiles unchanged, and wakes
/// every chunk within reach of a changed tile.
pub fn apply(store: &mut ChunkStore, world_gen: &WorldGen, transfers: &[Transfer]) -> ApplySummary {
    let mut net: BTreeMap<[i32; 3], (IVec3, i16)> = BTreeMap::new();
    let mut moved = 0u32;
    for transfer in transfers {
        moved += u32::from(transfer.amount);
        let amount = i16::from(transfer.amount);
        for (pos, change) in [(transfer.from, -amount), (transfer.to, amount)] {
            if !world_gen.is_ocean_reservoir(pos) {
                net.entry(key(pos)).or_insert((pos, 0)).1 += change;
            }
        }
    }
    let mut touched = BTreeSet::new();
    for (pos, change) in net.into_values().filter(|(_, change)| *change != 0) {
        let tile = store.tile(world_gen, pos);
        let depth = i16::from(tile.liquid_depth()) + change;
        debug_assert!(
            (0..=i16::from(MAX_DEPTH)).contains(&depth),
            "depth {depth} at {pos}"
        );
        let depth = depth.clamp(0, i16::from(MAX_DEPTH)) as u8;
        let kind = if depth == 0 {
            LiquidKind::None
        } else {
            LiquidKind::Water
        };
        store.set_tile(world_gen, pos, tile.with_liquid(kind, depth));
        for coord in chunks_near(pos) {
            if world_gen.in_world(coord.origin()) {
                store.wake(world_gen, coord);
                touched.insert(coord);
            }
        }
    }
    ApplySummary { moved, touched }
}
