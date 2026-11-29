use bevy_math::IVec3;
use noumena_world::{
    ChunkCoord, GenError, LiquidKind, MaterialRegistry, Shape, WorldConfig, WorldGen,
    base_materials, generate_chunk,
};

use crate::{hash, small_world};

#[test]
fn edge_chunks_are_ocean_or_basalt() {
    let (world_gen, registry) = small_world(7);
    let basalt = registry.index_of("noumena.base:basalt").unwrap();
    let air = registry.index_of("noumena.base:air").unwrap();
    let extent = world_gen.config.chunk_extent();
    let mut water = 0;
    for (cx, cy) in [(0, 0), (0, 20), (extent.x - 1, 10), (30, extent.y - 1)] {
        for cz in 0..extent.z {
            let tiles = generate_chunk(&world_gen, ChunkCoord(IVec3::new(cx, cy, cz)))
                .to_tiles()
                .unwrap();
            for tile in tiles.iter() {
                match tile.shape() {
                    Shape::Solid | Shape::Floor => assert_eq!(tile.material(), basalt),
                    Shape::Open => assert_eq!(tile.material(), air),
                    other => panic!("unexpected {other:?} at the map edge"),
                }
                water += usize::from(tile.liquid_kind() == LiquidKind::Water);
            }
        }
    }
    assert!(water > 0, "the edge ocean holds water");
}

#[test]
fn sample_region_contains_cave_water_and_ore() {
    let mut registry = MaterialRegistry::default();
    let world_gen = WorldGen::new(0, WorldConfig::default(), &mut registry).unwrap();
    let ores: Vec<_> = ["coal_ore", "iron_ore", "copper_ore"]
        .map(|id| registry.index_of(&format!("noumena.base:{id}")).unwrap())
        .to_vec();
    let air = registry.index_of("noumena.base:air").unwrap();
    let (mut cave_air, mut cave_water, mut ore) = (0, 0, 0);
    for cx in 60..68 {
        for cy in 60..68 {
            let coord = ChunkCoord(IVec3::new(cx, cy, 1));
            let tiles = generate_chunk(&world_gen, coord).to_tiles().unwrap();
            for (index, tile) in tiles.iter().enumerate() {
                let pos = coord.origin() + coord.local_tile(index);
                let underground = pos.z < world_gen.surface_level(pos.x, pos.y) - 2;
                let open = tile.shape() != Shape::Solid && tile.material() == air;
                let wet = tile.liquid_kind() == LiquidKind::Water;
                cave_air += usize::from(underground && open && !wet);
                cave_water += usize::from(underground && open && wet);
                ore += usize::from(ores.contains(&tile.material()));
            }
        }
    }
    assert!(
        cave_air > 0 && cave_water > 0 && ore > 0,
        "{cave_air} {cave_water} {ore}"
    );
}

#[test]
fn from_parts_rebuilds_the_same_generator() {
    let (world_gen, registry) = small_world(7);
    let rebuilt = MaterialRegistry::rebuild(&registry.ids(), &base_materials()).unwrap();
    let config = world_gen.config.clone();
    let again = WorldGen::from_parts(7, config, world_gen.continent.clone(), &rebuilt).unwrap();
    let coord = ChunkCoord(IVec3::new(32, 32, 2));
    assert_eq!(hash(&world_gen, coord), hash(&again, coord));
}

#[test]
fn ocean_reservoir_is_the_ring_and_beyond() {
    let (world_gen, _) = small_world(7);
    let sea = world_gen.config.sea_level as i32;
    assert!(world_gen.is_ocean_reservoir(IVec3::new(5, 5, sea - 1)));
    assert!(
        world_gen.is_ocean_reservoir(IVec3::new(-1, 100, sea + 10)),
        "outside the world"
    );
    assert!(
        !world_gen.is_ocean_reservoir(IVec3::new(5, 5, sea)),
        "above sea level"
    );
    assert!(
        !world_gen.is_ocean_reservoir(IVec3::new(1024, 1024, sea - 1)),
        "inland"
    );
    assert!(
        world_gen.surface_level(5, 5) < sea,
        "the ring's floor is under water"
    );
    assert!(world_gen.in_world(IVec3::new(0, 2047, 63)));
    assert!(!world_gen.in_world(IVec3::new(0, 2048, 0)));
    assert!(!world_gen.in_world(IVec3::new(0, 0, 64)) && !world_gen.in_world(IVec3::new(-1, 0, 0)));
}

#[test]
fn rejects_invalid_parts() {
    let (world_gen, registry) = small_world(7);
    let continent = || world_gen.continent.clone();
    let wrong = WorldConfig {
        width: 4096,
        ..world_gen.config.clone()
    };
    assert!(matches!(
        WorldGen::from_parts(7, wrong, continent(), &registry),
        Err(GenError::ContinentData(_))
    ));
    let empty = MaterialRegistry::default();
    let missing = WorldGen::from_parts(7, world_gen.config.clone(), continent(), &empty);
    assert!(matches!(missing, Err(GenError::Registry(_))));
    let bad = WorldConfig {
        levels: 20,
        ..WorldConfig::default()
    };
    let mut fresh = MaterialRegistry::default();
    assert!(matches!(
        WorldGen::new(7, bad, &mut fresh),
        Err(GenError::Config(_))
    ));
}
