//! Planning one liquid tick. Every decision reads the tiles as they were at the start of the tick and
//! depends only on a tile's neighbourhood, never on the order tiles are visited, so a symmetric flood
//! stays exactly symmetric and transfers never chain within a tick.
//!
//! The rules, in order:
//! 1. **Fall:** water moves into the open tile below, as much as fits.
//! 2. **Spread:** what is left moves one unit into each horizontal neighbour at least two lower.
//!    Neighbours are taken in groups of equal depth, lowest first, and a group is taken only if the
//!    source stays at least as deep as each receiver was, so water levels out without sloshing.
//!    A destination accepts all the spreads aimed at it, or none if they don't all fit.
//! 3. **Reservoir:** a tile for which [`WorldGen::is_ocean_reservoir`] holds is an endless source and
//!    sink: it never changes depth, and what flows into it vanishes.

use std::collections::BTreeMap;

use bevy_math::IVec3;
use noumena_world::{
    CHUNK_TILES, Chunk, ChunkCoord, ChunkStore, LiquidKind, Shape, Tile, WorldGen,
};

/// The deepest a tile's liquid can be.
pub const MAX_DEPTH: u8 = 7;

/// North (−y), east, south, west.
const SIDES: [IVec3; 4] = [IVec3::NEG_Y, IVec3::X, IVec3::Y, IVec3::NEG_X];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub from: IVec3,
    pub to: IVec3,
    pub amount: u8,
}

/// A tile as liquids see it.
#[derive(Clone, Copy)]
struct Cell {
    open: bool,
    depth: u8,
    reservoir: bool,
}

/// A map key that orders positions like chunks: by z, then y, then x.
pub(crate) fn key(pos: IVec3) -> [i32; 3] {
    [pos.z, pos.y, pos.x]
}

fn has_water(tile: Tile) -> bool {
    tile.liquid_kind() == LiquidKind::Water && tile.liquid_depth() > 0
}

/// Positions holding water in `chunks`, chunk by chunk and in index order within each.
fn can_emit(world_gen: &WorldGen, pos: IVec3) -> bool {
    // Reservoir-to-reservoir transfers are forbidden by both fall and spread rules.
    // Interior ocean tiles therefore cannot emit, regardless of their neighbors' depths.
    !world_gen.is_ocean_reservoir(pos)
        || !world_gen.is_ocean_reservoir(pos - IVec3::Z)
        || SIDES
            .iter()
            .any(|side| !world_gen.is_ocean_reservoir(pos + *side))
}

fn water_tiles(store: &mut ChunkStore, world_gen: &WorldGen, chunks: &[ChunkCoord]) -> Vec<IVec3> {
    let mut found = Vec::new();
    for coord in chunks {
        let at = |index: usize| coord.origin() + coord.local_tile(index);
        match store.chunk(world_gen, *coord) {
            Chunk::Uniform(tile) if has_water(*tile) => found.extend(
                (0..CHUNK_TILES)
                    .map(at)
                    .filter(|pos| can_emit(world_gen, *pos)),
            ),
            Chunk::Dense(tiles) => {
                let wet = tiles.iter().enumerate().filter(|(_, t)| has_water(**t));
                found.extend(
                    wet.map(|(index, _)| at(index))
                        .filter(|pos| can_emit(world_gen, *pos)),
                );
            }
            _ => {}
        }
    }
    found
}

struct Snapshot<'a> {
    store: &'a mut ChunkStore,
    world_gen: &'a WorldGen,
    cells: BTreeMap<[i32; 3], Cell>,
}

impl Snapshot<'_> {
    fn cell(&mut self, pos: IVec3) -> Cell {
        if let Some(cell) = self.cells.get(&key(pos)) {
            return *cell;
        }
        let tile = self.store.tile(self.world_gen, pos);
        let kind = tile.liquid_kind();
        let cell = Cell {
            open: tile.shape() != Shape::Solid && kind != LiquidKind::Magma,
            depth: if kind == LiquidKind::Water {
                tile.liquid_depth()
            } else {
                0
            },
            reservoir: self.world_gen.is_ocean_reservoir(pos),
        };
        self.cells.insert(key(pos), cell);
        cell
    }
}

/// Of a source's lower neighbours, the deepest depth it may spread to: the largest group prefix
/// (lowest first) after which the source is still at least as deep as each receiver was.
fn spread_limit(remaining: u8, mut depths: Vec<u8>) -> Option<u8> {
    depths.sort_unstable();
    let mut limit = None;
    for (taken, depth) in depths.iter().enumerate() {
        let group_end = depths.get(taken + 1) != Some(depth);
        if group_end {
            if usize::from(remaining) < taken + 1 + usize::from(*depth) {
                break;
            }
            limit = Some(*depth);
        }
    }
    limit
}

/// Plans one liquid tick for the water in `chunks`, which should be in coordinate order.
pub fn plan(store: &mut ChunkStore, world_gen: &WorldGen, chunks: &[ChunkCoord]) -> Vec<Transfer> {
    let sources = water_tiles(store, world_gen, chunks);
    let mut snap = Snapshot {
        store,
        world_gen,
        cells: BTreeMap::new(),
    };
    let mut fall_in: BTreeMap<[i32; 3], u8> = BTreeMap::new();
    let mut planned: Vec<(IVec3, Option<Transfer>, Vec<IVec3>)> = Vec::with_capacity(sources.len());
    for pos in sources {
        let source = snap.cell(pos);
        let below = snap.cell(pos - IVec3::Z);
        let mut fall = None;
        if source.open && below.open && !(source.reservoir && below.reservoir) {
            let room = if below.reservoir {
                source.depth
            } else {
                MAX_DEPTH - below.depth
            };
            let amount = if source.reservoir {
                room
            } else {
                room.min(source.depth)
            };
            if amount > 0 {
                fall = Some(Transfer {
                    from: pos,
                    to: pos - IVec3::Z,
                    amount,
                });
                *fall_in.entry(key(pos - IVec3::Z)).or_default() += amount;
            }
        }
        let fell = if source.reservoir {
            0
        } else {
            fall.map_or(0, |f| f.amount)
        };
        let level = source.depth - fell;
        let lower: Vec<(IVec3, u8)> = SIDES
            .iter()
            .map(|side| (pos + *side, snap.cell(pos + *side)))
            .filter(|(_, n)| n.open && !(source.reservoir && n.reservoir) && n.depth + 2 <= level)
            .map(|(n, cell)| (n, cell.depth))
            .collect();
        let limit = if source.reservoir {
            lower.iter().map(|(_, d)| *d).max()
        } else {
            spread_limit(level, lower.iter().map(|(_, d)| *d).collect())
        };
        let spreads = lower.iter().filter(|(_, d)| limit.is_some_and(|l| *d <= l));
        planned.push((pos, fall, spreads.map(|(n, _)| *n).collect()));
    }
    let mut requests: BTreeMap<[i32; 3], u8> = BTreeMap::new();
    for (_, _, spreads) in &planned {
        for to in spreads {
            *requests.entry(key(*to)).or_default() += 1;
        }
    }
    let mut accepts = |to: IVec3| {
        let cell = snap.cell(to);
        let room = MAX_DEPTH - cell.depth - fall_in.get(&key(to)).copied().unwrap_or(0);
        cell.reservoir || requests[&key(to)] <= room
    };
    let mut transfers = Vec::new();
    for (from, fall, spreads) in planned {
        transfers.extend(fall);
        for to in spreads {
            if accepts(to) {
                transfers.push(Transfer {
                    from,
                    to,
                    amount: 1,
                });
            }
        }
    }
    transfers
}

#[cfg(test)]
mod tests;
