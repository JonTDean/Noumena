//! Path requests the host refuses, each faulting the system that made it before any request of
//! its call is served; and paths, unavailable as a package initializes.
use super::walker::{Step, Walker};
use super::{EAST, MAX, MIN, WEST, chunk, coord, request};
use crate::fixtures::app;
use crate::{disabled, status, ticks};
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, FaultCode, PathRequest};
use noumena_sim::{ModDiagnostics, PathCache};

/// Runs `requests` from the far system at tick 1: what became of it, the last fault's message,
/// how many calls it was answered and how many maps its searches kept.
fn refused(requests: Vec<PathRequest>) -> (Option<SystemStatus>, String, usize, usize) {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        ..Walker::default()
    };
    *walker.script.lock().unwrap() = [((1, "t.m:far"), vec![Step::Paths(requests)])].into();
    let mut app = app(walker.clone());
    ticks(&mut app, 1);
    let faults = &app.world().resource::<ModDiagnostics>().0;
    let message = faults.back().map_or(String::new(), |f| f.message.clone());
    let answered = walker.found.lock().unwrap().len();
    let kept = app.world().resource::<PathCache>().kept().0;
    (status(&app, "t.m:far"), message, answered, kept)
}

#[test]
fn malformed_oversized_or_undeclared_path_requests_fault_their_system() {
    let path = request(WEST, EAST, 2048, 256);
    let within = |min: IVec3, max: IVec3| {
        let bounds = Bounds {
            min: coord(min),
            max: coord(max),
        };
        PathRequest { bounds, ..path }
    };
    let flat = IVec3::new(MAX.x, MIN.y, MAX.z);
    let past = PathRequest {
        goal: coord(MAX),
        ..path
    };
    // The bounds reach into the next chunk east, outside the footprint.
    let outside = within(MIN, IVec3::new(40, MAX.y, MAX.z));
    let vast = within(IVec3::ZERO, IVec3::new(1025, 1024, 1));
    let cases = [
        (
            "empty path bounds",
            FaultCode::Malformed,
            vec![within(MIN, flat)],
        ),
        // A tile past a map's 1,048,576, checked before the endpoints.
        ("path domain tiles", FaultCode::Limit, vec![vast]),
        (
            "path endpoints outside",
            FaultCode::Malformed,
            vec![path, past],
        ),
        (
            "outside the footprint",
            FaultCode::Footprint,
            vec![path, outside],
        ),
        // Every request's form and tiles, before any request's footprint.
        (
            "path endpoints outside",
            FaultCode::Malformed,
            vec![outside, past],
        ),
        ("path domain tiles", FaultCode::Limit, vec![outside, vast]),
        (
            "path search limit",
            FaultCode::Limit,
            vec![PathRequest {
                max_nodes: 2049,
                ..path
            }],
        ),
        (
            "path search limit",
            FaultCode::Limit,
            vec![PathRequest {
                max_steps: 257,
                ..path
            }],
        ),
        ("path request count", FaultCode::Limit, vec![path; 65]),
    ];
    for (case, (message, code, requests)) in cases.into_iter().enumerate() {
        let (far, fault, answered, kept) = refused(requests);
        assert_eq!(far, disabled(code, 1), "case {case}: {message}");
        assert!(fault.contains(message), "case {case}: {message}: {fault}");
        // No request of the call was served: none built or kept a map.
        assert_eq!((answered, kept), (0, 0), "case {case}: {message}");
    }
    let (far, _, answered, kept) = refused(vec![path]);
    assert_eq!((far, answered, kept), (Some(SystemStatus::Enabled), 1, 1));
}

#[test]
fn paths_are_unavailable_as_a_package_initializes() {
    let walker = Walker {
        footprint: vec![chunk(MIN)],
        initialize: vec![request(WEST, EAST, 2048, 256)],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    let refused = *walker.initialized.lock().unwrap();
    assert_eq!(refused, Some(FaultCode::Unavailable));
    // Like any read the engine cannot serve yet, it faults nothing.
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
}
