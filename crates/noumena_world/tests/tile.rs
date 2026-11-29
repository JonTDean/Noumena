use bevy_math::IVec3;
use noumena_world::{
    ChunkCoord, LiquidKind, MaterialDef, MaterialIndex, MaterialRegistry, RegistryError, Shape,
    Tile, WorldConfig, base_materials,
};

fn def(id: &str) -> MaterialDef {
    MaterialDef {
        id: id.to_owned(),
        name: id.to_owned(),
        color: [1, 2, 3],
        solid: true,
        hardness: 1,
        permeable: false,
    }
}

#[test]
fn fields_round_trip_independently() {
    let base = Tile::default();
    let material = Tile::new(MaterialIndex(321), Shape::Solid);
    assert_eq!(material.material(), MaterialIndex(321));
    assert_eq!(material.shape(), Shape::Solid);
    assert_eq!(material.liquid_kind(), LiquidKind::None);
    let shaped = Tile::new(MaterialIndex(0), Shape::RampW);
    assert_eq!(
        (shaped.material(), shaped.shape()),
        (MaterialIndex(0), Shape::RampW)
    );
    let wet = base.with_liquid(LiquidKind::Water, 5);
    assert_eq!(
        (wet.liquid_kind(), wet.liquid_depth()),
        (LiquidKind::Water, 5)
    );
    assert_eq!((wet.material(), wet.flags()), (base.material(), 0));
    let flagged = base.with_flags(1234);
    assert_eq!((flagged.flags(), flagged.liquid_depth()), (1234, 0));
}

#[test]
fn layout_is_12_4_2_3_11() {
    let tile = Tile::new(MaterialIndex(4095), Shape::StairsBoth)
        .with_liquid(LiquidKind::Magma, 7)
        .with_flags(2047);
    let expected = 4095 | (9 << 12) | (2 << 16) | (7 << 18) | (2047 << 21);
    assert_eq!(tile.bits(), expected);
    assert_eq!(tile.bits(), 0xFFFE_9FFF);
}

#[test]
#[should_panic(expected = "liquid depth 8 > 7")]
fn depth_over_7_panics() {
    let _ = Tile::default().with_liquid(LiquidKind::Water, 8);
}

#[test]
#[should_panic(expected = "flags 2048 do not fit in 11 bits")]
fn flags_over_11_bits_panics() {
    let _ = Tile::default().with_flags(2048);
}

#[test]
fn from_bits_rejects_unknown_shape_and_kind() {
    assert!(Tile::from_bits(15 << 12).is_err());
    assert!(Tile::from_bits(3 << 16).is_err());
    let tile = Tile::new(MaterialIndex(7), Shape::Floor).with_liquid(LiquidKind::Water, 3);
    assert_eq!(Tile::from_bits(tile.bits()), Ok(tile));
}

#[test]
fn register_is_idempotent() {
    let mut registry = MaterialRegistry::default();
    let a = registry.register(def("test:a")).unwrap();
    let again = registry.register(def("test:a")).unwrap();
    assert_eq!(a, again);
    assert_eq!(registry.ids(), vec!["test:a".to_owned()]);
    assert_eq!(registry.index_of("test:a"), Some(a));
    assert_eq!(registry.def(a).id, "test:a");
}

#[test]
fn registry_full_at_4096() {
    let mut registry = MaterialRegistry::default();
    for n in 0..4096 {
        registry.register(def(&format!("test:{n}"))).unwrap();
    }
    assert_eq!(
        registry.register(def("test:extra")),
        Err(RegistryError::Full)
    );
}

#[test]
fn rebuild_preserves_save_order() {
    let mut registry = MaterialRegistry::default();
    registry.register(def("test:b")).unwrap();
    registry.register(def("test:a")).unwrap();
    let defs = [def("test:a"), def("test:b")];
    let order = ["test:a".to_owned(), "test:b".to_owned()];
    let rebuilt = MaterialRegistry::rebuild(&order, &defs).unwrap();
    assert_eq!(rebuilt.index_of("test:a"), Some(MaterialIndex(0)));
    assert_eq!(rebuilt.index_of("test:b"), Some(MaterialIndex(1)));
    let unknown = MaterialRegistry::rebuild(&["test:zz".to_owned()], &defs);
    assert_eq!(
        unknown.err(),
        Some(RegistryError::Unknown("test:zz".to_owned()))
    );
}

#[test]
fn base_materials_ids_are_unique_and_namespaced() {
    let defs = base_materials();
    let mut ids: Vec<&str> = defs.iter().map(|d| d.id.as_str()).collect();
    assert!(ids.iter().all(|id| id.starts_with("noumena.base:")));
    assert!(ids.contains(&"noumena.base:air") && ids.contains(&"noumena.base:granite"));
    let air = defs.iter().find(|d| d.id == "noumena.base:air").unwrap();
    assert!(!air.solid && air.permeable);
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

#[test]
fn chunk_coord_floor_division_and_local_index_round_trip() {
    assert_eq!(
        ChunkCoord::of(IVec3::new(-1, 0, 0)),
        ChunkCoord(IVec3::new(-1, 0, 0))
    );
    assert_eq!(
        ChunkCoord::of(IVec3::new(31, 32, 15)),
        ChunkCoord(IVec3::new(0, 1, 0))
    );
    for tile in [
        IVec3::new(-1, -33, -17),
        IVec3::new(5, 70, 40),
        IVec3::new(31, 31, 15),
    ] {
        let coord = ChunkCoord::of(tile);
        let index = ChunkCoord::local_index(tile);
        assert!(index < 16_384);
        assert_eq!(coord.local_tile(index), tile - coord.origin());
    }
}

#[test]
fn chunk_coords_order_by_z_then_y_then_x() {
    let mut coords = [
        ChunkCoord(IVec3::new(1, 0, 0)),
        ChunkCoord(IVec3::new(0, 0, 1)),
        ChunkCoord(IVec3::new(0, 1, 0)),
    ];
    coords.sort();
    let z: Vec<i32> = coords.iter().map(|c| c.0.z).collect();
    assert_eq!(z, vec![0, 0, 1]);
    assert_eq!(coords[0], ChunkCoord(IVec3::new(1, 0, 0)));
}

#[test]
fn default_config_validates() {
    let config = WorldConfig::default();
    assert_eq!(
        (config.width, config.depth, config.levels),
        (4096, 4096, 64)
    );
    assert_eq!((config.surface_level, config.sea_level), (40, 40));
    assert!(config.validate().is_ok());
    let bad = WorldConfig {
        levels: 20,
        ..WorldConfig::default()
    };
    assert!(bad.validate().is_err());
}

#[test]
fn chunk_extent_is_128_128_4() {
    assert_eq!(
        WorldConfig::default().chunk_extent(),
        IVec3::new(128, 128, 4)
    );
}

#[test]
fn with_levels_keeps_sea_level_proportional() {
    assert_eq!(WorldConfig::with_levels(64), WorldConfig::default());
    let short = WorldConfig::with_levels(32);
    assert_eq!(
        (short.levels, short.surface_level, short.sea_level),
        (32, 20, 20)
    );
    assert!(short.validate().is_ok());
    assert!(WorldConfig::with_levels(20).validate().is_err());
}
