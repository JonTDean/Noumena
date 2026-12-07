//! The chunk store: every chunk the server holds, in the form its state calls for. Chunks that were
//! never written are pristine and can always be regenerated; only modified chunks reach the hash and
//! saves.

mod accounting;
mod deferred;
mod dirty;
mod revisions;
pub use accounting::world_hash;
pub use deferred::SavedChunk;

use noumena_save::SaveReader;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock};

use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;

use self::dirty::DirtyLevels;
use super::Chunk;
use crate::config::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord};
use crate::tile::Tile;
use crate::worldgen::{WorldGen, generate_chunk};

/// The six face neighbours of a chunk.
pub(super) const FACES: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// Individual tiles and lifecycle flags can be edited through an entry. Full representations
/// must be installed with [`ChunkStore::insert_loaded`] so pending input and hash commitments
/// move with the replacement.
///
/// ```compile_fail,E0616
/// use noumena_world::{Chunk, ChunkEntry};
/// fn bypass_pending(entry: &mut ChunkEntry, replacement: Chunk) {
///     entry.chunk = replacement;
/// }
/// ```
#[derive(Debug)]
pub struct ChunkEntry {
    pub(super) chunk: Chunk,
    /// Written since generation (or loaded from a save). Only modified chunks are hashed and saved.
    pub modified: bool,
    /// No liquid in the chunk can move. Derived state: never hashed or saved.
    pub settled: bool,
    /// The last tick the chunk was in the active set.
    pub last_active: u64,
    /// The chunk's content hash, cached until it may have changed.
    pub(super) hash: OnceLock<u64>,
    /// Written since the last lifecycle pass, which then checks whether it can become uniform.
    pub(super) unscanned: bool,
}

impl ChunkEntry {
    /// The readable representation exposed by [`ChunkStore::entry`].
    pub fn chunk(&self) -> &Chunk {
        &self.chunk
    }

    /// Low-level tile write. Preserves the existing modified, settled and stream-dirty flags.
    /// Use [`ChunkStore::set_tile`] for normal simulation edits and liquid wakeups.
    pub fn set_raw_tile(&mut self, index: usize, tile: Tile) {
        self.chunk.set(index, tile);
    }

    fn new(chunk: Chunk, tick: u64) -> ChunkEntry {
        ChunkEntry {
            chunk,
            modified: false,
            settled: true,
            last_active: tick,
            hash: OnceLock::new(),
            unscanned: false,
        }
    }

    fn content_hash(&self) -> u64 {
        *self.hash.get_or_init(|| {
            self.chunk
                .content_hash()
                .expect("the store only holds chunks it encoded itself")
        })
    }
}

#[derive(Resource, Default, Debug)]
pub struct ChunkStore {
    pub(super) entries: BTreeMap<ChunkCoord, ChunkEntry>,
    dirty: DirtyLevels,
    pub(super) revisions: revisions::Revisions,
    pub(super) source: Option<Arc<Mutex<SaveReader>>>,
    pending: usize,
    unchecked: BTreeSet<ChunkCoord>,
    /// The tick of the latest lifecycle pass; new entries count as active then.
    pub(super) tick: u64,
}

impl ChunkStore {
    /// The entry for `coord`, generated if absent and decompressed if compressed, without treating
    /// it as written.
    pub(super) fn readable(&mut self, world_gen: &WorldGen, coord: ChunkCoord) -> &mut ChunkEntry {
        self.try_readable(world_gen, coord)
            .expect("prepare deferred chunks before infallible access")
    }

    /// Creates residency metadata without reading a deferred payload.
    pub(super) fn metadata(&mut self, world_gen: &WorldGen, coord: ChunkCoord) -> &mut ChunkEntry {
        let tick = self.tick;
        self.entries
            .entry(coord)
            .or_insert_with(|| ChunkEntry::new(generate_chunk(world_gen, coord), tick))
    }

    /// The entry for `coord`, always readable. Its cached hash is dropped, since the caller may
    /// write through it.
    pub fn entry(&mut self, world_gen: &WorldGen, coord: ChunkCoord) -> &mut ChunkEntry {
        self.revisions.replace(coord);
        self.writable(world_gen, coord)
    }

    fn writable(&mut self, world_gen: &WorldGen, coord: ChunkCoord) -> &mut ChunkEntry {
        let entry = self.readable(world_gen, coord);
        entry.hash = OnceLock::new();
        entry.unscanned = true;
        entry
    }

    /// The tile at `pos`; outside the world, the rock, ocean or air beyond the edge.
    pub fn tile(&mut self, world_gen: &WorldGen, pos: IVec3) -> Tile {
        if !world_gen.in_world(pos) {
            return world_gen.outside_tile(pos);
        }
        self.readable(world_gen, ChunkCoord::of(pos))
            .chunk
            .get(ChunkCoord::local_index(pos))
    }

    /// Writes a tile: marks its chunk modified and unsettled, marks its level dirty (and the
    /// neighbouring chunk's, on an x or y edge), and wakes the six neighbouring chunks. Writes outside
    /// the world are ignored.
    pub fn set_tile(&mut self, world_gen: &WorldGen, pos: IVec3, tile: Tile) {
        if !world_gen.in_world(pos) {
            return;
        }
        let coord = ChunkCoord::of(pos);
        let level = 1u16 << pos.z.rem_euclid(CHUNK_SIZE_Z);
        let entry = self.writable(world_gen, coord);
        let index = ChunkCoord::local_index(pos);
        let changed = entry.chunk.get(index).traversal_shape() != tile.traversal_shape();
        entry.chunk.set(index, tile);
        entry.modified = true;
        entry.settled = false;
        if changed {
            self.revisions.change(coord, pos.z.rem_euclid(CHUNK_SIZE_Z));
        }
        self.dirty.mark(coord, level);
        let (x, y) = (
            pos.x.rem_euclid(CHUNK_SIZE_XY),
            pos.y.rem_euclid(CHUNK_SIZE_XY),
        );
        let last = CHUNK_SIZE_XY - 1;
        let edges = [
            (x == 0, IVec3::NEG_X),
            (x == last, IVec3::X),
            (y == 0, IVec3::NEG_Y),
            (y == last, IVec3::Y),
        ];
        for (on_edge, step) in edges {
            let neighbour = ChunkCoord(coord.0 + step);
            if on_edge && world_gen.in_world(neighbour.origin()) {
                self.dirty.mark(neighbour, level);
            }
        }
        for step in FACES {
            self.wake(world_gen, ChunkCoord(coord.0 + step));
        }
    }

    #[must_use]
    pub fn contains(&self, coord: ChunkCoord) -> bool {
        self.entries.contains_key(&coord)
    }

    /// One bit per local level with pending changes in `coord`.
    #[must_use]
    pub fn dirty_levels(&self, coord: ChunkCoord) -> u16 {
        self.dirty.pending(coord)
    }

    /// Consumes one pending level, rotating among chunks and then over the levels within each.
    pub fn take_dirty_level(&mut self) -> Option<(ChunkCoord, u32)> {
        self.dirty.take_next()
    }

    /// Chunks with dirty levels, in coordinate order, clearing their dirty bits.
    pub fn take_dirty(&mut self) -> Vec<(ChunkCoord, u16)> {
        self.dirty.take_all()
    }

    /// Modified chunks, in coordinate order.
    pub fn modified(&self) -> impl Iterator<Item = (ChunkCoord, &Chunk)> {
        self.entries
            .iter()
            .filter(|(_, e)| e.modified)
            .map(|(c, e)| (*c, &e.chunk))
    }

    /// Adds a chunk read from a save: modified, unsettled until its liquids are checked, and dirty
    /// on every level.
    pub fn insert_loaded(&mut self, coord: ChunkCoord, chunk: Chunk) {
        let unchecked = matches!(chunk, Chunk::Compressed(_));
        self.insert_validated(coord, chunk);
        if unchecked {
            self.unchecked.insert(coord);
        }
    }

    /// Installs a representation after the caller has validated any externally encoded bytes.
    pub(crate) fn insert_validated(&mut self, coord: ChunkCoord, chunk: Chunk) {
        self.unchecked.remove(&coord);
        self.revisions.replace(coord);
        if self
            .entries
            .get(&coord)
            .is_some_and(|entry| matches!(entry.chunk, Chunk::Deferred(_)))
        {
            self.pending -= 1;
        }
        let mut entry = ChunkEntry::new(chunk, self.tick);
        entry.modified = true;
        entry.settled = false;
        entry.unscanned = true;
        if let Chunk::Deferred(saved) = &entry.chunk {
            self.pending += 1;
            entry
                .hash
                .set(saved.expected_hash)
                .expect("new entry has no cached hash");
        }
        self.entries.insert(coord, entry);
        self.dirty.mark(coord, u16::MAX);
    }
}
