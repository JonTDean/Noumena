use bevy_math::IVec3;
use noumena_world::{ChunkCoord, WorldConfig};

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
