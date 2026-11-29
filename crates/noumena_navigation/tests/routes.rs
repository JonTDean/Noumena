mod support;

use bevy_math::IVec3;
use noumena_navigation::PathError;
use noumena_world::Shape;
use support::Terrain;

#[test]
fn refines_a_multi_portal_route_across_a_chunk_stair_and_directed_drop() {
    let a = IVec3::new(29, 31, 15);
    let stair = a + IVec3::X * 4;
    let lip = stair + IVec3::Z + IVec3::Y * 2;
    let landing = lip + IVec3::X - IVec3::Z * 2;
    let mut world = Terrain::new(a - IVec3::Z, lip + IVec3::X);
    let mut expected = vec![a];
    world.set(a, Shape::Floor);
    for x in 1..=4 {
        let p = a + IVec3::X * x;
        world.set(p, Shape::Floor);
        expected.push(p);
    }
    world.set(stair, Shape::StairsUp);
    world.set(stair + IVec3::Z, Shape::StairsDown);
    expected.push(stair + IVec3::Z);
    for y in 1..=2 {
        let p = stair + IVec3::Z + IVec3::Y * y;
        world.set(p, Shape::Floor);
        expected.push(p);
    }
    world.set(lip + IVec3::X, Shape::Open);
    world.set(lip + IVec3::X - IVec3::Z, Shape::Open);
    world.set(landing, Shape::Floor);
    expected.push(landing);
    let mut map = world.map();
    assert_eq!(map.find_path(a, landing).unwrap(), expected);
    assert_eq!(map.find_path(landing, a), Err(PathError::NoRoute));
    for &p in &[a - IVec3::X, lip + IVec3::X, a - IVec3::Z] {
        assert_eq!(map.find_path(p, a), Err(PathError::InvalidEndpoint(p)));
    }
    // Break a link after caching success. A subsequent repair must invalidate cached failure too.
    world.set(stair, Shape::Floor);
    world.store.take_dirty();
    map.refresh(&world.generator, &mut world.store).unwrap();
    assert_eq!(map.find_path(a, landing), Err(PathError::NoRoute));
    world.set(stair, Shape::StairsUp);
    map.refresh(&world.generator, &mut world.store).unwrap();
    assert_eq!(map.find_path(a, landing).unwrap(), expected);
}

#[test]
fn cache_and_rebuild_preserve_logical_budget_and_deterministic_ties() {
    let start = IVec3::new(29, 2, 2);
    let goal = start + IVec3::X * 5;
    let mut world = Terrain::new(start - IVec3::Y, goal + IVec3::Y);
    for x in 0..=5 {
        for y in -1..=1 {
            if (x, y) != (2, 0) {
                world.set(start + IVec3::new(x, y, 0), Shape::Floor);
            }
        }
    }
    let mut warm = world.map();
    let full = warm.find_path(start, goal).unwrap();
    assert_eq!(full.first(), Some(&start));
    assert_eq!(full.last(), Some(&goal));
    assert!(full.windows(2).all(|w| warm.can_step(w[0], w[1])));
    assert_eq!(
        warm.find_path_with_budget(start, start, 0).unwrap(),
        [start]
    );
    assert_eq!(
        warm.find_path_with_budget(start, goal, 0),
        Err(PathError::BudgetExceeded)
    );
    let mut reached = false;
    for budget in 1..=100 {
        let got = warm.find_path_with_budget(start, goal, budget);
        let cold = world.map().find_path_with_budget(start, goal, budget);
        assert_eq!(got, cold);
        if let Ok(path) = got {
            assert_eq!(full, path);
            reached = true;
            break;
        }
    }
    assert!(reached);
    for (i, p) in full.iter().enumerate() {
        assert_eq!(warm.find_path(*p, goal).unwrap(), full[i..]);
    }
}

#[test]
fn disconnected_pockets_of_one_slice_can_route_through_a_neighbor_chunk() {
    let a = IVec3::new(30, 2, 4);
    let goal = a + IVec3::Y * 2;
    let mut world = Terrain::new(a, goal + IVec3::X * 2);
    for x in 0..=2 {
        world.set(a + IVec3::X * x, Shape::Floor);
        world.set(goal + IVec3::X * x, Shape::Floor);
    }
    let bridge = a + IVec3::new(2, 1, 0);
    world.set(bridge, Shape::Floor);
    let mut map = world.map();
    let path = map.find_path(a, goal).unwrap();
    assert!(path.contains(&bridge));
    assert!(path.windows(2).all(|w| map.can_step(w[0], w[1])));
    world.set(bridge, Shape::Solid);
    map.refresh(&world.generator, &mut world.store).unwrap();
    assert_eq!(map.find_path(a, goal), Err(PathError::NoRoute));
    for budget in 0..=3 {
        let cached = map.find_path_with_budget(a, goal, budget);
        assert_eq!(cached, world.map().find_path_with_budget(a, goal, budget));
    }
}
