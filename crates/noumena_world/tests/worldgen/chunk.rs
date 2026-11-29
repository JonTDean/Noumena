use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy_math::IVec3;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord, Shape};

use crate::{Reader, hash, small_world};

#[test]
fn generation_is_pure() {
    let (a, _) = small_world(7);
    let (b, _) = small_world(7);
    let coord = ChunkCoord(IVec3::new(32, 32, 2));
    assert_eq!(hash(&a, coord), hash(&a, coord));
    assert_eq!(hash(&a, coord), hash(&b, coord));
    let (other, _) = small_world(8);
    assert_ne!(hash(&a, coord), hash(&other, coord));
}

#[test]
fn generation_order_independent() {
    let (world_gen, _) = small_world(7);
    let coords: Vec<ChunkCoord> = (0..24)
        .map(|i| ChunkCoord(IVec3::new(28 + i % 6, 30 + i / 6, 1 + i % 2)))
        .collect();
    let forward: BTreeMap<_, _> = coords.iter().map(|c| (*c, hash(&world_gen, *c))).collect();
    let mut shuffled = coords.clone();
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    for i in (1..shuffled.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        shuffled.swap(i, (state % (i as u64 + 1)) as usize);
    }
    assert_ne!(shuffled, coords);
    let backward: BTreeMap<_, _> = shuffled
        .iter()
        .map(|c| (*c, hash(&world_gen, *c)))
        .collect();
    assert_eq!(forward, backward);
}

#[test]
fn surface_continuous_across_chunk_edges() {
    let (world_gen, _) = small_world(7);
    let mut reader = Reader {
        world_gen: &world_gen,
        chunks: HashMap::new(),
    };
    let mut levels = BTreeSet::new();
    for cx in 30..34 {
        let border = (cx + 1) * CHUNK_SIZE_XY;
        for y in 30 * CHUNK_SIZE_XY..32 * CHUNK_SIZE_XY {
            for x in [border - 1, border] {
                let surface = world_gen.surface_level(x, y);
                levels.insert(surface);
                let ground = reader.tile(IVec3::new(x, y, surface));
                assert_eq!(
                    ground.shape(),
                    Shape::Floor,
                    "ground at ({x}, {y}, {surface})"
                );
                let above = reader.tile(IVec3::new(x, y, surface + 1));
                assert_eq!(above.shape(), Shape::Open, "above ground at ({x}, {y})");
            }
        }
    }
    assert!(
        levels.len() > 2,
        "the sampled surface should vary, got {levels:?}"
    );
}

#[test]
fn air_above_surface_rock_below() {
    let (world_gen, registry) = small_world(7);
    let basalt = registry.index_of("noumena.base:basalt").unwrap();
    let mut reader = Reader {
        world_gen: &world_gen,
        chunks: HashMap::new(),
    };
    let top = world_gen.config.levels as i32 - 1;
    for (x, y) in [(1000, 1000), (1010, 1040), (1100, 990), (950, 1130)] {
        let surface = world_gen.surface_level(x, y);
        for z in surface + 1..=top.min(surface + 6) {
            assert_eq!(reader.tile(IVec3::new(x, y, z)).shape(), Shape::Open);
        }
        assert_eq!(reader.tile(IVec3::new(x, y, surface)).shape(), Shape::Floor);
        for z in [surface - 1, surface - 2] {
            assert_eq!(
                reader.tile(IVec3::new(x, y, z)).shape(),
                Shape::Solid,
                "z {z}"
            );
        }
        let bedrock = reader.tile(IVec3::new(x, y, 0));
        assert_eq!(
            (bedrock.shape(), bedrock.material()),
            (Shape::Solid, basalt)
        );
    }
}
