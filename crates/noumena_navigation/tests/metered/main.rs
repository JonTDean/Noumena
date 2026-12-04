//! Maps built under a memory limit, over staged shapes, and searched without remembered routes.
mod frontier;
#[path = "../support/mod.rs"]
mod support;

use bevy_math::IVec3;
use noumena_navigation::{MapError, NavigationMap, PathError};
use noumena_world::{CHUNK_SIZE_XY, Shape};
use support::Terrain;

/// Two floor tiles either side of a chunk boundary, each its own region, linked both ways.
fn pair() -> (Terrain, IVec3, IVec3) {
    let (a, b) = (IVec3::new(31, 5, 1), IVec3::new(32, 5, 1));
    let mut world = Terrain::new(IVec3::new(30, 4, 0), IVec3::new(35, 6, 1));
    world.set(a, Shape::Floor);
    world.set(b, Shape::Floor);
    (world, a, b)
}

fn within(world: &mut Terrain, limit: usize) -> Result<NavigationMap, MapError> {
    NavigationMap::build_within(
        &world.generator,
        &mut world.store,
        world.bounds,
        &|_| None,
        limit,
    )
}

#[test]
fn a_map_holds_what_its_meter_charges_and_is_refused_one_byte_short_of_its_peak() {
    let (mut world, ..) = pair();
    let map = world.map();
    // 6 x 3 x 2 tiles: a shape and a label each.
    let dense = 36 * (1 + 4);
    // Two chunks of two levels: four revisions, (IVec3, u64) each, in a vector of four.
    let revisions = 4 * size_of::<(IVec3, u64)>();
    // Two regions (an anchor and a portal vector, 40 bytes) in a vector of four, and one portal
    // (two positions and a destination, 32 bytes) each, in a vector of four.
    let (regions, portals) = (4 * 40, 2 * 4 * 32);
    assert_eq!(map.logical_bytes(), dense + revisions + regions + portals);
    // At its peak the build held a search stack of a chunk's slice, and no portal yet.
    let stack = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize * size_of::<IVec3>();
    let peak = dense + revisions + regions + stack;
    assert_eq!(map.peak_bytes(), peak);
    let held = within(&mut world, peak).expect("within its peak");
    assert_eq!(held.logical_bytes(), map.logical_bytes());
    assert_eq!(within(&mut world, peak - 1).err(), Some(MapError::Memory));
    assert_eq!(within(&mut world, 0).err(), Some(MapError::Memory));
}

#[test]
fn staged_shapes_build_the_map_the_written_terrain_would() {
    // A floor across the boundary, broken by a solid tile a write will open.
    let (mut world, a, b) = pair();
    let (gap, far) = (b + IVec3::X, b + IVec3::X * 2);
    world.set(far, Shape::Floor);
    let staged = |p: IVec3| (p == gap).then_some(Shape::Floor);
    let generator = &world.generator;
    let mut map = NavigationMap::build_within(
        generator,
        &mut world.store,
        world.bounds,
        &staged,
        usize::MAX,
    )
    .unwrap();
    assert!(
        map.is_current(&world.store),
        "the committed terrain's revisions"
    );
    world.set(gap, Shape::Floor);
    assert!(!map.is_current(&world.store));
    let mut written = world.map();
    assert_eq!(
        (map.logical_bytes(), map.peak_bytes()),
        (written.logical_bytes(), written.peak_bytes())
    );
    let tiles = (30..=35).flat_map(|x| (4..=6).flat_map(move |y| (0..=1).map(move |z| (x, y, z))));
    for p in tiles.map(|(x, y, z)| IVec3::new(x, y, z)) {
        assert_eq!(map.region_at(p), written.region_at(p), "{p}");
        let portals = |m: &NavigationMap| m.portals_from(p).collect::<Vec<_>>();
        assert_eq!(portals(&map), portals(&written), "{p}");
    }
    for (from, to) in [(a, far), (far, a), (gap, b)] {
        let route = written.find_path(from, to);
        assert!(route.is_ok(), "{from} to {to}");
        assert_eq!(map.find_path(from, to), route);
    }
}

#[test]
fn a_search_finds_what_a_remembered_route_would_and_counts_its_work() {
    let (mut world, a, b) = pair();
    let far = b + IVec3::X;
    world.set(far, Shape::Floor);
    let mut map = world.map();
    let (route, work) = map.search(a, far, NavigationMap::DEFAULT_BUDGET);
    assert_eq!(route, Ok(vec![a, b, far]));
    assert!(work > 0);
    assert_eq!(map.search(a, far, work), (route.clone(), work));
    assert_eq!(
        map.search(a, far, work - 1).0,
        Err(PathError::BudgetExceeded)
    );
    assert_eq!(map.find_path_with_budget(a, far, work), route);
    assert_eq!(map.search(a, a, 0), (Ok(vec![a]), 0));
    let solid = a - IVec3::X;
    let refused = Err(PathError::InvalidEndpoint(solid));
    assert_eq!(map.search(solid, a, 9), (refused.clone(), 0));
    assert_eq!(map.search(a, solid, 9), (refused, 0));
}
