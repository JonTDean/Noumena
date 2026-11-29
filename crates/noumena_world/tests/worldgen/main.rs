//! World generation tests: one target, one module per generation stage, sharing the helpers below.

mod continent;
mod generator;

use noumena_world::{MaterialRegistry, WorldConfig, WorldGen};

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
