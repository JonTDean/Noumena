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
    // Two chunks of two levels: four revisions, 24 bytes each on every platform, in a vector of
    // four.
    let revisions = 4 * 24;
    // Two regions (an anchor and a portal vector, 40 bytes) in a vector of four, and one portal
    // (two positions and a destination, 32 bytes) each, in a vector of four.
    let (regions, portals) = (4 * 40, 2 * 4 * 32);
    assert_eq!(map.logical_bytes(), dense + revisions + regions + portals);
    // At its peak the build held a search stack of a chunk's slice, and no portal yet.
    let stack = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize * 12;
    let peak = dense + revisions + regions + stack;
    assert_eq!(map.peak_bytes(), peak);
    let held = within(&mut world, peak).expect("within its peak");
    assert_eq!(held.logical_bytes(), map.logical_bytes());
    assert_eq!(within(&mut world, peak - 1).err(), Some(MapError::Memory));
    assert_eq!(within(&mut world, 0).err(), Some(MapError::Memory));
}

#[test]
fn a_build_that_peaks_as_it_links_its_last_portal_is_refused_one_byte_short() {
    // Floor pairs across the chunk boundary at x = 31/32 on every other row: 128 single-tile
    // regions, each linked to its pair alone.
    let mut world = Terrain::new(IVec3::new(31, 0, 0), IVec3::new(32, 127, 1));
    let tiles: Vec<_> = (0..64)
        .flat_map(|y| [31, 32].map(|x| IVec3::new(x, 2 * y, 1)))
        .collect();
    for &tile in &tiles {
        world.set(tile, Shape::Floor);
    }
    let map = world.map();
    // 2 x 128 x 2 tiles; eight chunks of two levels, a revision each; 128 regions in a vector of
    // 128; and one portal each, in a vector of four.
    let (dense, revisions) = (512 * (1 + 4), 16 * 24);
    let (regions, portals) = (128 * 40, 128 * 4 * 32);
    assert_eq!(map.logical_bytes(), dense + revisions + regions + portals);
    // Labelling held at most the search stack and both buffers of the regions' vector as it grew
    // from 64 to 128, 12,288 + 7,680 bytes: less than the regions and portals it ends with.
    assert_eq!(map.peak_bytes(), map.logical_bytes());
    let peak = map.peak_bytes();
    let held = within(&mut world, peak).expect("within its peak");
    let portals = |m: &NavigationMap, p| m.portals_from(p).collect::<Vec<_>>();
    for &tile in &tiles {
        assert_eq!(portals(&held, tile).len(), 1, "{tile}");
        assert_eq!(portals(&held, tile), portals(&map, tile), "{tile}");
    }
    assert_eq!(within(&mut world, peak - 1).err(), Some(MapError::Memory));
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
    assert!(!map.is_current(&world.store), "over a staged shape");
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
fn a_map_over_staged_shapes_refreshes_to_the_committed_terrain_within_its_limit() {
    let (mut world, a, b) = pair();
    let peak = world.map().peak_bytes();
    let staged = |p: IVec3| (p == b).then_some(Shape::Solid);
    let generator = &world.generator;
    let built =
        NavigationMap::build_within(generator, &mut world.store, world.bounds, &staged, peak);
    let mut map = built.unwrap();
    assert_eq!(map.find_path(a, b), Err(PathError::InvalidEndpoint(b)));
    assert_eq!(map.refresh(&world.generator, &mut world.store), Ok(true));
    assert!(map.is_current(&world.store));
    assert_eq!(map.find_path(a, b), Ok(vec![a, b]));
    // Three lone tiles make five regions, whose vector outgrows the limit as it is labelled:
    // the refresh is refused, and the committed snapshot kept.
    let lone = [(34, 4), (34, 6), (35, 5)].map(|(x, y)| IVec3::new(x, y, 1));
    for tile in lone {
        world.set(tile, Shape::Floor);
    }
    let refreshed = map.refresh(&world.generator, &mut world.store);
    assert_eq!(refreshed, Err(MapError::Memory));
    assert_eq!(
        (map.region_at(lone[0]), map.find_path(a, b)),
        (None, Ok(vec![a, b]))
    );
    assert!(world.map().peak_bytes() > peak);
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
