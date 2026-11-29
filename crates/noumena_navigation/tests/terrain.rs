mod support;
use bevy_math::IVec3;
use noumena_navigation::NavigationBounds;
use noumena_world::{Chunk, ChunkCoord, ChunkStore, Shape};
use support::Terrain;

#[test]
fn footprint_is_clipped_and_all_terrain_reads_are_fallible() {
    let mut world = Terrain::new(IVec3::new(-7, 0, 15), IVec3::new(32, 1, 16));
    assert_eq!(world.bounds.required_chunks().count(), 4);
    assert!(
        NavigationBounds::clipped(&world.generator, IVec3::splat(-3), IVec3::splat(-1)).is_err()
    );
    let pos = IVec3::new(32, 0, 16);
    world.set(pos, Shape::Floor);
    let mut map = world.map();
    assert!(map.is_walkable(pos));
    assert!(!map.is_walkable(pos + IVec3::X));
    let coord = ChunkCoord::of(pos);
    world
        .store
        .insert_loaded(coord, Chunk::Compressed(vec![0xee]));
    assert!(!map.is_current(&world.store));
    assert!(map.refresh(&world.generator, &mut world.store).is_err());
    assert!(map.is_walkable(pos));
    assert!(!map.is_current(&ChunkStore::default()));
}
