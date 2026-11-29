use bevy_math::IVec3;
use noumena_world::{GenError, MaterialRegistry, WorldConfig, WorldGen};

use crate::small_world;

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
