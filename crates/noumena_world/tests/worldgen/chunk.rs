use std::collections::HashMap;

use bevy_math::IVec3;
use noumena_world::{ChunkCoord, Shape};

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
