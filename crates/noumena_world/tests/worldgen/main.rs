//! World generation tests: one target, one module per generation stage, sharing the helpers below.

mod chunk;
mod continent;
mod generator;

use std::collections::HashMap;

use bevy_math::IVec3;
use noumena_world::{
    Chunk, ChunkCoord, MaterialRegistry, Tile, WorldConfig, WorldGen, generate_chunk,
};

/// A quarter-size world (2048 × 2048 tiles) with the base materials registered.
pub fn small_world(seed: u64) -> (WorldGen, MaterialRegistry) {
    let config = WorldConfig {
        width: 2048,
        depth: 2048,
        ..WorldConfig::default()
    };
    let mut registry = MaterialRegistry::default();
    let world_gen = WorldGen::new(seed, config, &mut registry).unwrap();
    (world_gen, registry)
}

pub fn hash(world_gen: &WorldGen, coord: ChunkCoord) -> u64 {
    generate_chunk(world_gen, coord).content_hash().unwrap()
}

/// Reads tiles from generated chunks, generating each chunk once.
pub struct Reader<'a> {
    pub world_gen: &'a WorldGen,
    pub chunks: HashMap<ChunkCoord, Chunk>,
}

impl Reader<'_> {
    pub fn tile(&mut self, pos: IVec3) -> Tile {
        let coord = ChunkCoord::of(pos);
        let world_gen = self.world_gen;
        let chunk = self
            .chunks
            .entry(coord)
            .or_insert_with(|| generate_chunk(world_gen, coord));
        chunk.get(ChunkCoord::local_index(pos))
    }
}
