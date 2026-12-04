//! Domains at the world's height edges, and a kept domain outside a system's footprint.
use super::super::walker::{Script, Step, Walker};
use super::super::{EAST, MAX, MIN, WEST, chunk, coord, expected, layout, request, tile};
use crate::fixtures::app;
use crate::{disabled, status, ticks};
use bevy_app::App;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, FaultCode, PathOutcome, PathRequest};
use noumena_sim::{ModDiagnostics, PathCache};

/// The world's levels: four chunks of 16.
const LEVELS: i32 = 64;

fn last_fault(app: &App) -> String {
    let faults = &app.world().resource::<ModDiagnostics>().0;
    faults.back().map_or(String::new(), |f| f.message.clone())
}

/// The corridor's search through the box's column, from level `min` to below level `max`.
fn column(min: i32, max: i32) -> PathRequest {
    let bounds = Bounds {
        min: coord(MIN.with_z(min)),
        max: coord(MAX.with_z(max)),
    };
    PathRequest {
        bounds,
        ..request(WEST, EAST, 2048, 256)
    }
}

/// A walker whose systems declare every chunk of the box's column.
fn column_walker() -> Walker {
    let levels = (0..LEVELS / 16).map(|z| chunk(MIN.with_z(16 * z)));
    Walker {
        footprint: levels.collect(),
        ..Walker::default()
    }
}

#[test]
fn a_domain_may_span_the_worlds_height_and_no_level_past_it() {
    let walker = column_walker();
    let mut app = app(walker.clone());
    let material = tile(&mut app, MIN).material();
    let whole = column(0, LEVELS);
    *walker.script.lock().unwrap() = Script::from([
        ((1, "t.m:far"), layout(material).to_vec()),
        ((2, "t.m:far"), vec![Step::Paths(vec![whole])]),
    ]);
    ticks(&mut app, 1);
    let found = expected(&mut app, &[whole]);
    ticks(&mut app, 1);
    assert!(matches!(&found[0], PathOutcome::Found(steps) if steps.len() == 7));
    let calls = walker.found.lock().unwrap().clone();
    assert_eq!(calls, [(2, "t.m:far".to_owned(), found)]);
    // A level above the top or below the bottom lies in no chunk of the world.
    for past in [column(0, LEVELS + 1), column(-1, LEVELS)] {
        let walker = column_walker();
        let mut app = crate::fixtures::app(walker.clone());
        let script = [((1, "t.m:far"), vec![Step::Paths(vec![past])])];
        *walker.script.lock().unwrap() = Script::from(script);
        ticks(&mut app, 1);
        assert_eq!(status(&app, "t.m:far"), disabled(FaultCode::Footprint, 1));
        assert!(last_fault(&app).contains("outside the footprint"));
    }
}

#[test]
fn a_kept_domain_outside_a_systems_footprint_still_faults_it() {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        undeclared: vec!["t.m:sow"],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    let material = tile(&mut app, MIN).material();
    let whole = || vec![Step::Paths(vec![request(WEST, EAST, 2048, 256)])];
    *walker.script.lock().unwrap() = Script::from([
        ((1, "t.m:far"), layout(material).to_vec()),
        ((2, "t.m:far"), whole()),
        ((2, "t.m:sow"), whole()),
    ]);
    ticks(&mut app, 2);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(status(&app, "t.m:sow"), disabled(FaultCode::Footprint, 2));
    assert!(last_fault(&app).contains("outside the footprint"));
    // The far system's map was kept, and never served to the sow system.
    let cache = app.world().resource::<PathCache>();
    assert_eq!((cache.kept().0, cache.served().0), (1, 0));
    assert_eq!(walker.found.lock().unwrap().len(), 1);
}
