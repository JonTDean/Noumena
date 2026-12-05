//! Mods search paths through the terrain as their batch leaves it, inside the footprint each
//! system declares: what the engine's own map finds over the same tiles, the route's steps after
//! the start and at most as many as asked, and a budget of nodes no search outruns.
mod caps;
mod faults;
mod kept;
mod refusals;
mod walker;

use crate::fixtures::app;
use crate::{status, ticks};
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, Chunk, Coord, PathOutcome, PathRequest};
use noumena_navigation::{NavigationBounds, NavigationMap, PathError};
use noumena_world::{ChunkCoord, ChunkStore, MaterialIndex, Shape, Tile, WorldGen};
use walker::{Step, Walker};

/// A box of solid rock but for a corridor of floor along x, from `WEST` to `EAST`.
const MIN: IVec3 = IVec3::new(4, 4, 1);
const MAX: IVec3 = IVec3::new(12, 8, 4);
const WEST: IVec3 = IVec3::new(4, 6, 2);
const EAST: IVec3 = IVec3::new(11, 6, 2);
/// A tile of the corridor a wall may close.
const WALL: IVec3 = IVec3::new(8, 6, 2);

fn coord(position: IVec3) -> Coord {
    let [x, y, z] = position.to_array();
    Coord { x, y, z }
}

fn ivec(position: Coord) -> IVec3 {
    IVec3::new(position.x, position.y, position.z)
}

fn chunk(position: IVec3) -> Chunk {
    let [x, y, z] = ChunkCoord::of(position).0.to_array();
    Chunk { x, y, z }
}

fn tile(app: &mut App, position: IVec3) -> Tile {
    let world = app.world_mut();
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        store.tile(world.resource::<WorldGen>(), position)
    })
}

/// Writes of `shape` in `material` at each of `positions`.
fn writes(material: MaterialIndex, shape: Shape, positions: &[IVec3]) -> Step {
    let bits = Tile::new(material, shape).bits();
    Step::Write(positions.iter().map(|&p| (coord(p), bits)).collect())
}

/// Every tile of the box, rock, then its corridor, floor.
fn layout(material: MaterialIndex) -> [Step; 2] {
    let rows = (MIN.z..MAX.z).flat_map(|z| (MIN.y..MAX.y).map(move |y| (y, z)));
    let tiles: Vec<_> = rows
        .flat_map(|(y, z)| (MIN.x..MAX.x).map(move |x| IVec3::new(x, y, z)))
        .collect();
    let corridor: Vec<_> = (WEST.x..=EAST.x)
        .map(|x| IVec3::new(x, WEST.y, WEST.z))
        .collect();
    [
        writes(material, Shape::Solid, &tiles),
        writes(material, Shape::Floor, &corridor),
    ]
}

/// A path from `start` to `goal` through the box, visiting at most `max_nodes` nodes.
fn request(start: IVec3, goal: IVec3, max_nodes: u32, max_steps: u32) -> PathRequest {
    let bounds = Bounds {
        min: coord(MIN),
        max: coord(MAX),
    };
    let (start, goal) = (coord(start), coord(goal));
    PathRequest {
        bounds,
        start,
        goal,
        max_nodes,
        max_steps,
    }
}

/// What the engine's map of `request`'s box, built from the committed terrain, finds for it.
fn expected(app: &mut App, requests: &[PathRequest]) -> Vec<PathOutcome> {
    let world = app.world_mut();
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let outcome = |request: &PathRequest| {
            let (lo, hi) = (
                ivec(request.bounds.min),
                ivec(request.bounds.max) - IVec3::ONE,
            );
            let bounds = NavigationBounds::clipped(generator, lo, hi).unwrap();
            let map = NavigationMap::build(generator, &mut store, bounds).unwrap();
            let (start, goal) = (ivec(request.start), ivec(request.goal));
            match map.search(start, goal, request.max_nodes as usize).0 {
                Ok(route) => {
                    let steps = route.into_iter().skip(1).take(request.max_steps as usize);
                    PathOutcome::Found(steps.map(coord).collect())
                }
                Err(PathError::BudgetExceeded) => PathOutcome::Budget,
                Err(_) => PathOutcome::Unreachable,
            }
        };
        requests.iter().map(outcome).collect()
    })
}

#[test]
fn paths_find_what_the_engine_map_does_over_the_terrain_the_batch_leaves() {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    let material = tile(&mut app, MIN).material();
    // The whole corridor; its first three steps; one node; no move; and a start in the rock.
    let requests = vec![
        request(WEST, EAST, 2048, 256),
        request(WEST, EAST, 2048, 3),
        request(WEST, EAST, 1, 256),
        request(WEST, WEST, 0, 0),
        request(WEST - IVec3::Y, EAST, 2048, 256),
    ];
    let paths = Step::Paths(requests.clone());
    let wall = writes(material, Shape::Solid, &[WALL]);
    *walker.script.lock().unwrap() = [
        ((1, "t.m:far"), layout(material).to_vec()),
        // A wall closes the corridor between the far system's two searches; the sow system's
        // runs after the far system's batch commits.
        ((2, "t.m:far"), vec![paths.clone(), wall, paths.clone()]),
        ((2, "t.m:sow"), vec![paths]),
    ]
    .into();
    ticks(&mut app, 1);
    let open = expected(&mut app, &requests);
    ticks(&mut app, 1);
    let walled = expected(&mut app, &requests);
    for system in ["t.m:far", "t.m:sow"] {
        assert_eq!(status(&app, system), Some(SystemStatus::Enabled));
    }
    let found = walker.found.lock().unwrap().clone();
    let at = |system: &str, outcomes: &Vec<PathOutcome>| (2, system.to_owned(), outcomes.clone());
    let calls = [
        at("t.m:far", &open),
        at("t.m:far", &walled),
        at("t.m:sow", &walled),
    ];
    assert_eq!(found, calls);
    let steps = |n| {
        (1..=n)
            .map(|dx| coord(WEST + IVec3::X * dx))
            .collect::<Vec<_>>()
    };
    let found = |n| PathOutcome::Found(steps(n));
    assert_eq!(
        open[..4],
        [found(7), found(3), PathOutcome::Budget, found(0)]
    );
    assert_eq!(open[4], PathOutcome::Unreachable);
    assert_eq!(walled[0], PathOutcome::Unreachable);
}

#[test]
fn directed_drop_edges_use_staged_geometry_and_recheck_warm_footprints() {
    use noumena_mod_sdk::{EdgeMask, FaultCode, NeighborRequest};
    let high = IVec3::new(8, 6, 6);
    let landing = IVec3::new(9, 6, 2);
    let walker = Walker {
        footprint: vec![chunk(high)],
        undeclared: vec!["t.m:graze"],
        ..Default::default()
    };
    let mut app = app(walker.clone());
    let material = tile(&mut app, high).material();
    let min = IVec3::new(7, 5, 1);
    let max = IVec3::new(11, 8, 8);
    let volume = (min.z..max.z)
        .flat_map(|z| {
            (min.y..max.y).flat_map(move |y| (min.x..max.x).map(move |x| IVec3::new(x, y, z)))
        })
        .collect::<Vec<_>>();
    let shaft = (3..=6).map(|z| IVec3::new(9, 6, z)).collect::<Vec<_>>();
    let mut forward = EdgeMask::default();
    assert!(forward.insert(coord(high), coord(landing)));
    let bounds = Bounds {
        min: coord(min),
        max: coord(max),
    };
    let edge = |p| NeighborRequest {
        bounds,
        start: coord(p),
    };
    let read = Step::Neighbors(vec![
        (edge(high), forward),
        (edge(landing), EdgeMask::default()),
    ]);
    *walker.script.lock().unwrap() = [
        (
            (1, "t.m:far"),
            vec![
                writes(material, Shape::Solid, &volume),
                writes(material, Shape::Floor, &[high, landing]),
                writes(material, Shape::Open, &shaft),
                read.clone(),
            ],
        ),
        ((1, "t.m:sow"), vec![read.clone()]),
        ((1, "t.m:graze"), vec![read]),
    ]
    .into();
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(status(&app, "t.m:sow"), Some(SystemStatus::Enabled));
    assert_eq!(
        status(&app, "t.m:graze"),
        crate::disabled(FaultCode::Footprint, 1)
    );
}
