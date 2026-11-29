//! Representation-aware memory and stable logical hash accounting.
use super::{ChunkEntry, ChunkStore};
use crate::{CHUNK_TILES, Chunk, ChunkCoord, MaterialRegistry, Tile, WorldGen};
use noumena_core::StateHasher;

impl ChunkStore {
    /// Chunks whose tile representation is in memory and directly readable.
    #[must_use]
    pub fn resident_chunks(&self) -> usize {
        self.entries
            .values()
            .filter(|entry| matches!(entry.chunk, Chunk::Uniform(_) | Chunk::Dense(_)))
            .count()
    }

    /// Approximate heap and entry bytes held: dense chunks count their full 64 KiB.
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        let tiles = |chunk: &Chunk| match chunk {
            Chunk::Uniform(_) => 0,
            Chunk::Dense(_) => CHUNK_TILES * size_of::<Tile>(),
            Chunk::Compressed(bytes) => bytes.capacity(),
            Chunk::Deferred(saved) => saved.memory_bytes(),
        };
        self.entries
            .values()
            .map(|e| size_of::<ChunkEntry>() + tiles(&e.chunk))
            .sum::<usize>()
            + self.revisions.memory_bytes()
            + self.unchecked.len() * size_of::<ChunkCoord>()
    }

    /// Saved logical hash commitments in coordinate order, without forcing deferred IO.
    pub fn chunk_hashes(&self) -> Vec<([i32; 3], u64)> {
        self.entries
            .iter()
            .filter(|(_, entry)| entry.modified)
            .map(|(coord, entry)| (coord.0.to_array(), entry.content_hash()))
            .collect()
    }

    /// Hash of the modified chunks' logical tiles, in coordinate order.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        let mut hasher = StateHasher::new();
        for (coord, entry) in self.entries.iter().filter(|(_, e)| e.modified) {
            for axis in coord.0.to_array() {
                hasher.write_u64(i64::from(axis) as u64);
            }
            hasher.write_u64(entry.content_hash());
        }
        hasher.finish()
    }
}

/// The world's state hash: seed, config, material order, continent map and modified chunks.
#[must_use]
pub fn world_hash(world_gen: &WorldGen, registry: &MaterialRegistry, store: &ChunkStore) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(world_gen.seed);
    let c = &world_gen.config;
    for value in [c.width, c.depth, c.levels, c.surface_level, c.sea_level] {
        hasher.write_u64(u64::from(value));
    }
    let ids = registry.ids();
    hasher.write_u64(ids.len() as u64);
    for id in ids {
        hasher.write_u64(id.len() as u64);
        hasher.write_bytes(id.as_bytes());
    }
    hasher.write_bytes(&world_gen.continent.to_bytes());
    hasher.write_u64(store.content_hash());
    hasher.finish()
}
