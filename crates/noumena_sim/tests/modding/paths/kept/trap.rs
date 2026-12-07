//! A batch's staged tiles stay its own: a search over them is neither kept nor remembered, so a
//! system that writes, searches and then faults leaves later systems the committed terrain's
//! answers; and a domain with fewer tiles than the batch has edits still sees those inside it.
use super::super::walker::{Script, Step, Walker};
use super::super::{EAST, MAX, MIN, WALL, WEST, chunk, coord, expected, layout, request};
use super::super::{tile, writes};
use crate::fixtures::app;
use crate::{disabled, status, ticks};
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, FaultCode, PathOutcome, PathRequest};
use noumena_world::Shape;

fn walker() -> Walker {
    Walker {
        footprint: vec![chunk(MIN)],
        ..Walker::default()
    }
}

#[test]
fn a_search_over_a_faulted_batch_leaves_later_systems_the_committed_answer() {
    let walker = walker();
    let mut app = app(walker.clone());
    let material = tile(&mut app, MIN).material();
    let whole = request(WEST, EAST, 2048, 256);
    let short = request(WEST, EAST - IVec3::X, 2048, 256);
    let malformed = PathRequest {
        goal: coord(MAX),
        ..whole
    };
    // The far system keeps the box's map, walls the corridor and searches a new way over its
    // batch twice, the second on the map it holds, then faults; the sow system searches that
    // way after it.
    let far = vec![
        Step::Paths(vec![whole]),
        writes(material, Shape::Solid, &[WALL]),
        Step::Paths(vec![short, short]),
        Step::Paths(vec![malformed]),
    ];
    *walker.script.lock().unwrap() = Script::from([
        ((1, "t.m:far"), layout(material).to_vec()),
        ((2, "t.m:far"), far),
        ((2, "t.m:sow"), vec![Step::Paths(vec![short])]),
    ]);
    ticks(&mut app, 1);
    let open = expected(&mut app, &[whole, short]);
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), disabled(FaultCode::Malformed, 2));
    assert_eq!(status(&app, "t.m:sow"), Some(SystemStatus::Enabled));
    assert_eq!(tile(&mut app, WALL).shape(), Shape::Floor, "never walled");
    assert!(matches!(&open[1], PathOutcome::Found(_)));
    let at = |system: &str, outcomes: &[&PathOutcome]| {
        (
            2,
            system.to_owned(),
            outcomes.iter().copied().cloned().collect(),
        )
    };
    let walled = &PathOutcome::Unreachable;
    let calls = vec![
        at("t.m:far", &[&open[0]]),
        at("t.m:far", &[walled, walled]),
        at("t.m:sow", &[&open[1]]),
    ];
    assert_eq!(*walker.found.lock().unwrap(), calls);
}

#[test]
fn a_domain_with_fewer_tiles_than_the_batch_has_edits_sees_those_inside_it() {
    let walker = walker();
    let mut app = app(walker.clone());
    let material = tile(&mut app, MIN).material();
    // Three corridor tiles, the wall between the ends; and four edits, each walling it.
    let bounds = Bounds {
        min: coord(WALL - IVec3::X),
        max: coord(WALL + IVec3::new(2, 1, 1)),
    };
    let (start, goal) = (coord(WALL - IVec3::X), coord(WALL + IVec3::X));
    let narrow = PathRequest {
        bounds,
        start,
        goal,
        ..request(WEST, EAST, 2048, 256)
    };
    *walker.script.lock().unwrap() = Script::from([
        ((1, "t.m:far"), layout(material).to_vec()),
        (
            (2, "t.m:far"),
            vec![
                writes(material, Shape::Solid, &[WALL; 4]),
                Step::Paths(vec![narrow]),
            ],
        ),
    ]);
    ticks(&mut app, 1);
    let open = expected(&mut app, &[narrow]);
    assert!(matches!(&open[0], PathOutcome::Found(steps) if steps.len() == 2));
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let calls = walker.found.lock().unwrap().clone();
    assert_eq!(
        calls,
        [(2, "t.m:far".to_owned(), vec![PathOutcome::Unreachable])]
    );
}
