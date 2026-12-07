//! The work paths may take: a domain's tiles in credits each time a system's invocation admits
//! its map, once a terrain generation, against the system's and the session's caps; each map
//! within its memory cap; and the maps an invocation holds within its working set, the oldest
//! given up first and charged again if asked for again.
use super::walker::{Script, Step, Walker};
use super::{EAST, MAX, MIN, WALL, WEST, chunk, coord, layout, request, tile, writes};
use crate::fixtures::app;
use crate::{disabled, status, ticks};
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, FaultCode, PathRequest};
use noumena_navigation::{NavigationBounds, NavigationMap};
use noumena_sim::{ModDiagnostics, PathCaps};
use noumena_world::{ChunkStore, MaterialIndex, Shape, WorldGen};

/// The bytes the map of the box from `MIN` to `max` holds, and held at most as it was built.
fn bytes(app: &mut App, max: IVec3) -> (usize, usize) {
    let world = app.world_mut();
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let bounds = NavigationBounds::clipped(generator, MIN, max - IVec3::ONE).unwrap();
        let map = NavigationMap::build(generator, &mut store, bounds).unwrap();
        (map.logical_bytes(), map.peak_bytes())
    })
}

/// The caps a case runs under, made of the whole box's map's bytes: held, and at its peak.
type Caps = Box<dyn Fn((usize, usize)) -> PathCaps>;

/// Lays the corridor out at tick 1, then runs `script` at tick 2 under `caps`: what became of
/// the far and sow systems, and the last fault's message.
fn run(caps: &Caps, script: Script) -> ([Option<SystemStatus>; 2], String) {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    let material = tile(&mut app, MIN).material();
    *walker.script.lock().unwrap() = [((1, "t.m:far"), layout(material).to_vec())].into();
    ticks(&mut app, 1);
    let (whole, narrow) = (bytes(&mut app, MAX), bytes(&mut app, MAX - IVec3::X));
    assert!(narrow.0 < whole.0, "the narrow box's map is the smaller");
    app.insert_resource(caps(whole));
    *walker.script.lock().unwrap() = script;
    ticks(&mut app, 1);
    let faults = &app.world().resource::<ModDiagnostics>().0;
    let message = faults.back().map_or(String::new(), |f| f.message.clone());
    (
        ["t.m:far", "t.m:sow"].map(|system| status(&app, system)),
        message,
    )
}

fn tiles(system: u64, session: u64) -> Caps {
    Box::new(move |_| PathCaps {
        system,
        session,
        ..PathCaps::default()
    })
}

/// A working set holding the whole box's map alone, and `system` tiles.
fn one_map(system: u64) -> Caps {
    Box::new(move |(held, _)| PathCaps {
        system,
        working_set: held,
        ..PathCaps::default()
    })
}

/// Caps on a map's peak and on the working set, each `less` than the whole box's map needs.
fn memory(less: usize, set: bool) -> Caps {
    Box::new(move |(held, peak)| match set {
        true => PathCaps {
            working_set: held - less,
            ..PathCaps::default()
        },
        false => PathCaps {
            map: peak - less,
            ..PathCaps::default()
        },
    })
}

#[test]
fn paths_take_their_domains_tiles_and_memory_up_to_each_cap_and_no_further() {
    // The box holds 96 tiles; the narrow box, one column of x shorter, 84.
    let (v, n, wide) = (96, 84, u64::MAX);
    let whole = Step::Paths(vec![request(WEST, EAST, 2048, 256)]);
    let bounds = Bounds {
        min: coord(MIN),
        max: coord(MAX - IVec3::X),
    };
    let narrow = Step::Paths(vec![PathRequest {
        bounds,
        ..request(WEST, EAST - IVec3::X, 2048, 256)
    }]);
    // Any material the registry holds.
    let wall = writes(MaterialIndex(0), Shape::Solid, &[WALL]);
    let twice = Step::Paths(vec![request(WEST, EAST, 2048, 256); 2]);
    let far = |steps: &[&Step]| {
        let steps = steps.iter().map(|&step| step.clone()).collect();
        Script::from([((2, "t.m:far"), steps)])
    };
    let both =
        Script::from(["t.m:far", "t.m:sow"].map(|system| ((2, system), vec![whole.clone()])));
    let (enabled, limited) = (Some(SystemStatus::Enabled), disabled(FaultCode::Limit, 2));
    let (unlimited, tiles_spent) = ("", "path domain tiles");
    let cases = [
        // A domain's map is admitted once: asked for again, it is held and charges nothing.
        (
            tiles(v, wide),
            far(&[&twice, &whole]),
            [enabled, enabled],
            unlimited,
        ),
        // Each domain charges its own tiles.
        (
            tiles(v + n, wide),
            far(&[&whole, &narrow]),
            [enabled, enabled],
            unlimited,
        ),
        (
            tiles(v + n - 1, wide),
            far(&[&whole, &narrow]),
            [limited, enabled],
            tiles_spent,
        ),
        // A terrain write starts a new generation: the domain is admitted and charged again.
        (
            tiles(2 * v, wide),
            far(&[&whole, &wall, &whole]),
            [enabled, enabled],
            unlimited,
        ),
        (
            tiles(2 * v - 1, wide),
            far(&[&whole, &wall, &whole]),
            [limited, enabled],
            tiles_spent,
        ),
        // The systems of a tick share the session's tiles.
        (
            tiles(wide, 2 * v),
            both.clone(),
            [enabled, enabled],
            unlimited,
        ),
        (
            tiles(wide, 2 * v - 1),
            both,
            [enabled, limited],
            tiles_spent,
        ),
        // A working set of one map gives the first up for the second, and charges it again.
        (
            tiles(v + n, wide),
            far(&[&whole, &narrow, &whole]),
            [enabled, enabled],
            unlimited,
        ),
        (
            one_map(2 * v + n),
            far(&[&whole, &narrow, &whole]),
            [enabled, enabled],
            unlimited,
        ),
        (
            one_map(2 * v + n - 1),
            far(&[&whole, &narrow, &whole]),
            [limited, enabled],
            tiles_spent,
        ),
        // Each map is built within its memory cap, and held within the working set.
        (
            memory(0, false),
            far(&[&whole]),
            [enabled, enabled],
            unlimited,
        ),
        (
            memory(1, false),
            far(&[&whole]),
            [limited, enabled],
            "navigation map memory",
        ),
        (
            memory(0, true),
            far(&[&whole]),
            [enabled, enabled],
            unlimited,
        ),
        (
            memory(1, true),
            far(&[&whole]),
            [limited, enabled],
            "path working set",
        ),
    ];
    for (caps, script, expected, fault) in cases {
        let (statuses, message) = run(&caps, script);
        assert_eq!(statuses, expected, "{message}");
        assert!(message.contains(fault), "{fault}: {message}");
    }
}
