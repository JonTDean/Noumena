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
#[test]
fn supported_ramps_and_matching_stairs_link_in_both_directions() {
    let p = IVec3::new(31, 31, 15);
    for (shape, direction) in [
        (Shape::RampN, IVec3::NEG_Y),
        (Shape::RampE, IVec3::X),
        (Shape::RampS, IVec3::Y),
        (Shape::RampW, IVec3::NEG_X),
    ] {
        let mut world = Terrain::new(p - IVec3::ONE, p + IVec3::ONE);
        world.set(p, shape);
        let above = p + IVec3::Z;
        for offset in [IVec3::NEG_Y, IVec3::X, IVec3::Y, IVec3::NEG_X] {
            world.set(above + offset, Shape::Floor);
        }
        let map = world.map();
        assert!(map.can_step(p, above + direction));
        assert!(map.can_step(above + direction, p));
        assert!(!map.can_step(p, above - direction));
    }
    for lower in [Shape::StairsUp, Shape::StairsDown, Shape::StairsBoth] {
        for upper in [Shape::StairsUp, Shape::StairsDown, Shape::StairsBoth] {
            let mut world = Terrain::new(p, p + IVec3::Z);
            world.set(p, lower);
            world.set(p + IVec3::Z, upper);
            let valid = lower != Shape::StairsDown && upper != Shape::StairsUp;
            let map = world.map();
            assert_eq!(map.can_step(p, p + IVec3::Z), valid);
            assert_eq!(map.can_step(p + IVec3::Z, p), valid);
        }
    }
}

#[test]
fn drops_stop_at_first_support_and_allow_at_most_four_levels() {
    let lip = IVec3::new(31, 0, 19);
    let shaft = lip + IVec3::X;
    let landing = shaft - IVec3::Z * 4;
    let mut world = Terrain::new(IVec3::new(31, 0, 14), shaft);
    world.set(lip, Shape::Floor);
    for z in 0..4 {
        world.set(shaft - IVec3::Z * z, Shape::Open);
    }
    world.set(landing, Shape::Floor);
    world.set(landing - IVec3::Z, Shape::Floor);
    let mut map = world.map();
    assert!(map.can_step(lip, landing));
    assert!(!map.can_step(landing, lip));
    assert!(!map.can_step(lip, shaft));
    assert!(!map.refresh(&world.generator, &mut world.store).unwrap());
    world.set(shaft - IVec3::Z * 2, Shape::Solid);
    world.store.take_dirty();
    assert!(map.refresh(&world.generator, &mut world.store).unwrap());
    assert!(!map.can_step(lip, landing));
    world.set(shaft - IVec3::Z * 2, Shape::Floor);
    map.refresh(&world.generator, &mut world.store).unwrap();
    assert!(map.can_step(lip, shaft - IVec3::Z * 2));
    assert!(!map.can_step(lip, landing));
    world.set(shaft - IVec3::Z * 2, Shape::Open);
    world.set(landing, Shape::Open);
    map.refresh(&world.generator, &mut world.store).unwrap();
    assert!(!map.can_step(lip, landing - IVec3::Z));
}
