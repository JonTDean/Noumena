//! Unique domains past the kept maps' cap of 512: maps an open ledger holds are passed over, and
//! of the rest the oldest are given up first.
use super::super::walker::{Script, Step, Walker};
use super::super::{MIN, chunk, coord};
use crate::fixtures::app;
use crate::{status, ticks};
use bevy_app::App;
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, PathRequest};
use noumena_sim::PathCache;
use std::ops::Range;

/// A stationary search on the `i`th tile of the box's chunk at level 10, its domain that tile.
fn single(i: i32) -> PathRequest {
    let tile = IVec3::new(i % 32, i / 32, 10);
    let bounds = Bounds {
        min: coord(tile),
        max: coord(tile + IVec3::ONE),
    };
    let (start, goal) = (coord(tile), coord(tile));
    PathRequest {
        bounds,
        start,
        goal,
        max_nodes: 0,
        max_steps: 0,
    }
}

/// Searches of the single-tile domains `range`, 64 a call.
fn searches(range: Range<i32>) -> Vec<Step> {
    let requests: Vec<_> = range.map(single).collect();
    requests
        .chunks(64)
        .map(|call| Step::Paths(call.to_vec()))
        .collect()
}

/// The maps kept, and those served since the cache was made.
fn cache(app: &App) -> (usize, u64) {
    let cache = app.world().resource::<PathCache>();
    (cache.kept().0, cache.served().0)
}

#[test]
fn unique_domains_past_the_cap_pass_over_held_maps_and_give_up_the_oldest() {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    let then = |a: Range<i32>, b: Range<i32>| [searches(a), searches(b)].concat();
    *walker.script.lock().unwrap() = Script::from([
        ((1, "t.m:far"), searches(0..600)),
        ((2, "t.m:far"), then(0..100, 600..700)),
        ((3, "t.m:far"), then(0..100, 100..200)),
    ]);
    // The invocation's ledger held every map as it ran, so none could make room for the 513th
    // or any later one: the first 512 are kept.
    ticks(&mut app, 1);
    assert_eq!(cache(&app), (512, 0));
    // The first hundred are served and held again, the oldest maps though they are: tick 2's
    // new hundred pass them over and give up the next oldest.
    ticks(&mut app, 1);
    assert_eq!(cache(&app), (512, 100));
    // So the first hundred are served once more, and the next hundred built again.
    ticks(&mut app, 1);
    assert_eq!(cache(&app), (512, 200));
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(walker.found.lock().unwrap().len(), 10 + 4 + 4);
}

#[test]
fn a_kept_map_served_again_keeps_its_place_and_goes_first() {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    *walker.script.lock().unwrap() = Script::from([
        ((1, "t.m:far"), searches(0..512)),
        ((2, "t.m:far"), searches(0..1)),
        ((3, "t.m:far"), searches(512..513)),
        ((4, "t.m:far"), searches(0..1)),
    ]);
    // The first map served at tick 2 and held no longer, a new one at tick 3 gives it up, the
    // oldest still though just served; so tick 4 builds it again.
    ticks(&mut app, 2);
    assert_eq!(cache(&app), (512, 1));
    ticks(&mut app, 2);
    assert_eq!(cache(&app), (512, 1));
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
}
