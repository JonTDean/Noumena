//! Committed maps and searches kept across systems and ticks: a path's outcome is the same with
//! them kept as with them cleared, and as a fresh map's search, its budget of nodes included.
mod edges;
mod pressure;
mod trap;

use super::walker::{Script, Step, Walker};
use super::{EAST, MIN, WALL, WEST, chunk, expected, layout, request, tile, writes};
use crate::fixtures::app;
use crate::{disabled, status, ticks};
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{FaultCode, PathOutcome, PathRequest};
use noumena_navigation::{NavigationBounds, NavigationMap};
use noumena_sim::{ModDiagnostics, PathCache, PathCaps, world_state_hash};
use noumena_world::{ChunkStore, Shape, WorldGen};

/// The committed terrain's map of `request`'s box.
fn committed(app: &mut App, request: &PathRequest) -> NavigationMap {
    let world = app.world_mut();
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let [lo, hi] = [request.bounds.min, request.bounds.max].map(super::ivec);
        let bounds = NavigationBounds::clipped(generator, lo, hi - IVec3::ONE).unwrap();
        NavigationMap::build(generator, &mut store, bounds).unwrap()
    })
}

type Calls = Vec<(u64, String, Vec<PathOutcome>)>;

/// What a run of the corridor's searches found; what the engine's maps of the box, built fresh,
/// find before the wall, with it and once it is gone; and the world's state hash at the end.
struct Run {
    calls: Calls,
    open: Vec<PathOutcome>,
    walled: Vec<PathOutcome>,
    reopened: Vec<PathOutcome>,
    hash: u64,
    /// The maps and searches kept after tick 3, and those served then since it was made.
    kept: (usize, usize),
    served: (u64, u64),
}

/// Lays the corridor out at tick 1, then searches it from both systems at tick 2, from the far
/// system at tick 3, and, as the far system walls it at tick 4 and opens it again at tick 5,
/// from the sow system at ticks 4 and 6. Clears the kept maps and searches before each tick if
/// `cleared`.
fn run(cleared: bool) -> Run {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    let material = tile(&mut app, MIN).material();
    *walker.script.lock().unwrap() = [((1, "t.m:far"), layout(material).to_vec())].into();
    ticks(&mut app, 1);
    // The corridor's search a node short of its work, which runs out and is not remembered;
    // then the whole of it, remembered; then exactly its work, answered as remembered.
    let whole = request(WEST, EAST, 2048, 256);
    let work = committed(&mut app, &whole).search(WEST, EAST, 2048).1 as u32;
    let [short, exact] = [work - 1, work].map(|max_nodes| PathRequest { max_nodes, ..whole });
    let requests = vec![short, whole, exact];
    let open = expected(&mut app, &requests);
    let paths = || vec![Step::Paths(requests.clone())];
    let [wall, opening] =
        [Shape::Solid, Shape::Floor].map(|shape| writes(material, shape, &[WALL]));
    *walker.script.lock().unwrap() = Script::from([
        ((2, "t.m:far"), paths()),
        ((2, "t.m:sow"), paths()),
        ((3, "t.m:far"), paths()),
        ((4, "t.m:far"), vec![wall]),
        ((4, "t.m:sow"), paths()),
        ((5, "t.m:far"), vec![opening]),
        ((6, "t.m:sow"), paths()),
    ]);
    let (mut kept, mut walled) = (((0, 0), (0, 0)), Vec::new());
    for tick in 2..=6 {
        if cleared {
            app.insert_resource(PathCache::default());
        }
        ticks(&mut app, 1);
        if tick == 3 {
            let cache = app.world().resource::<PathCache>();
            kept = (cache.kept(), cache.served());
        }
        if tick == 4 {
            walled = expected(&mut app, &requests);
        }
    }
    let reopened = expected(&mut app, &requests);
    let calls = walker.found.lock().unwrap().clone();
    let ((kept, served), hash) = (kept, world_state_hash(app.world_mut()));
    Run {
        calls,
        open,
        walled,
        reopened,
        hash,
        kept,
        served,
    }
}

#[test]
fn kept_maps_and_searches_answer_as_fresh_ones_warm_or_cleared() {
    let warm = run(false);
    let (open, walled) = (&warm.open, &warm.walled);
    assert!(matches!(&open[1], PathOutcome::Found(steps) if steps.len() == 7));
    assert_eq!([&open[0], &open[2]], [&PathOutcome::Budget, &open[1]]);
    assert_eq!(walled[1], PathOutcome::Unreachable);
    let at = |tick, system: &str, outcomes: &Vec<_>| (tick, system.to_owned(), outcomes.clone());
    let calls = vec![
        at(2, "t.m:far", open),
        at(2, "t.m:sow", open),
        at(3, "t.m:far", open),
        at(4, "t.m:sow", walled),
        at(6, "t.m:sow", open),
    ];
    assert_eq!(warm.reopened, *open, "open again");
    assert_eq!(warm.calls, calls);
    // One map and one search kept. By tick 3, the map served to the sow system and then to the
    // far system; and every search but the far system's first two answered as remembered.
    assert_eq!((warm.kept, warm.served), ((1, 1), (2, 7)));
    let cleared = run(true);
    assert_eq!((&cleared.open, &cleared.walled), (open, walled));
    assert_eq!(cleared.calls, calls);
    assert_eq!(cleared.hash, warm.hash, "the cache is no state");
    // Cleared before tick 3: the map built afresh, and only its last search answered.
    assert_eq!((cleared.kept, cleared.served), ((1, 1), (0, 1)));
}

#[test]
fn a_kept_map_is_served_at_its_peak_and_refused_past_it_as_its_build_would_be() {
    // The map cap a byte short of the map's peak, warm or cleared; then at its peak, warm.
    for (cleared, short) in [(false, 1), (true, 1), (false, 0)] {
        let walker = Walker {
            footprint: vec![chunk(MIN)],
            ..Walker::default()
        };
        let mut app = app(walker.clone());
        let material = tile(&mut app, MIN).material();
        let whole = request(WEST, EAST, 2048, 256);
        *walker.script.lock().unwrap() = Script::from([
            ((1, "t.m:far"), layout(material).to_vec()),
            ((2, "t.m:far"), vec![Step::Paths(vec![whole])]),
            ((3, "t.m:far"), vec![Step::Paths(vec![whole])]),
        ]);
        ticks(&mut app, 2);
        assert_eq!(app.world().resource::<PathCache>().kept().0, 1);
        if cleared {
            app.insert_resource(PathCache::default());
        }
        let caps = short_of_peak(&mut app, &whole, short);
        app.insert_resource(caps);
        ticks(&mut app, 1);
        // The kept map was served, and refused past its peak.
        let served = app.world().resource::<PathCache>().served().0;
        assert_eq!(served, u64::from(!cleared), "{cleared}");
        if short == 0 {
            assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
            continue;
        }
        assert_eq!(
            status(&app, "t.m:far"),
            disabled(FaultCode::Limit, 3),
            "{cleared}"
        );
        let faults = &app.world().resource::<ModDiagnostics>().0;
        let fault = faults.back().map(|f| f.message.as_str());
        assert!(
            fault.is_some_and(|m| m.contains("navigation map memory")),
            "{fault:?}"
        );
    }
}

/// The caps with a map `short` bytes short of the peak of `request`'s map.
fn short_of_peak(app: &mut App, request: &PathRequest, short: usize) -> PathCaps {
    let map = committed(app, request).peak_bytes() - short;
    PathCaps {
        map,
        ..PathCaps::default()
    }
}
