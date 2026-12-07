//! Searches the host refuses, each faulting the system that made it: one of a component that
//! holds no places, of edible animals, within empty bounds, or past the work allowed one call,
//! one system's invocation or all systems in a tick.
use super::super::ecology_app;
use super::super::writes::writer::{ANIMAL, PLANT, Write, plant_payload};
use super::super::writes::{plants as plants_not_due, write_in};
use super::search::Search;
use crate::{disabled, status};
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, FaultCode};
use noumena_sim::ecology::{EcologyState, Plant};
use noumena_sim::{ModDiagnostics, SpatialCaps};
use noumena_world::ChunkCoord;
use std::collections::BTreeSet;

/// What became of `t.m:far` and `t.m:sow`, which run as plants do, and `t.m:graze`, which runs as
/// animals do; and the last fault's message.
type Outcome = ([Option<SystemStatus>; 3], String);

/// A batch for `t.m:far` to submit, made from the ecology as it runs.
type Batch = fn(&EcologyState) -> Vec<Write>;

fn none(_: &EcologyState) -> Vec<Write> {
    Vec::new()
}

/// Stages the first plant not yet due as it is.
fn restage(ecology: &EcologyState) -> Vec<Write> {
    let [(id, plant)] = plants_not_due(ecology, 1);
    vec![Write::Put(id, PLANT, plant_payload(&plant))]
}

/// Runs `searches` at the tick 1 under `caps`, once `t.m:far` has submitted `batch`.
fn run(caps: SpatialCaps, searches: Vec<Search>, batch: Batch) -> Outcome {
    let mut app = ecology_app();
    app.insert_resource(caps);
    let (app, _) = write_in(app, 1, |ecology, writer, _| {
        *writer.searches.lock().unwrap() = searches;
        batch(ecology)
    });
    let faults = &app.world().resource::<ModDiagnostics>().0;
    let message = faults
        .back()
        .map_or(String::new(), |fault| fault.message.clone());
    let statuses = ["t.m:far", "t.m:sow", "t.m:graze"].map(|system| status(&app, system));
    (statuses, message)
}

#[test]
fn malformed_searches_fault_their_system() {
    let at = IVec3::ZERO;
    let plant = Search::new(PLANT, at, 8);
    let cases = [
        ("not a plant or animal component", FaultCode::InvalidId, {
            Search::new("t.m:note", at, 8)
        }),
        ("edible membership is for plants", FaultCode::Malformed, {
            let edible = true;
            Search {
                edible,
                ..Search::new(ANIMAL, at, 8)
            }
        }),
        ("empty search bounds", FaultCode::Malformed, {
            let max = plant.bounds.min;
            let bounds = Bounds {
                max,
                ..plant.bounds
            };
            Search {
                bounds,
                ..plant.clone()
            }
        }),
    ];
    for (message, code, search) in cases {
        let ([far, ..], fault) = run(SpatialCaps::default(), vec![search], none);
        assert_eq!(far, disabled(code, 1), "{message}");
        assert!(fault.contains(message), "{message}: {fault}");
    }
}

#[test]
fn searches_work_up_to_each_cap_and_no_further() {
    // A search of the whole world probes each occupied bucket and visits every plant, in one
    // page: `v` visits in all.
    let app = ecology_app();
    let ecology = app.world().resource::<EcologyState>();
    let plants = ecology.plants();
    let chunk = |p: &Plant| ChunkCoord::of(p.position);
    let buckets: BTreeSet<_> = plants.values().map(chunk).collect();
    let v = (buckets.len() + plants.len()) as u64;
    assert!(plants.len() < 4096, "one page");
    let whole = |system| Search {
        system,
        limit: 4096,
        ..Search::new(PLANT, IVec3::ZERO, u32::MAX)
    };
    // A search of one plant's tile probes its chunk alone and visits each plant in it.
    let [(_, plant)] = plants_not_due(ecology, 1);
    let tile = Search {
        limit: 4096,
        ..Search::new(PLANT, plant.position, 0)
    };
    let t = 1 + plants
        .values()
        .filter(|p| chunk(p) == chunk(&plant))
        .count() as u64;
    let caps = |call, system, session| SpatialCaps {
        call,
        system,
        session,
    };
    let (enabled, limited) = (Some(SystemStatus::Enabled), disabled(FaultCode::Limit, 1));
    let (far, sow, wide) = (whole("t.m:far"), whole("t.m:sow"), u64::MAX);
    let (none, restage): (Batch, Batch) = (none, restage);
    let cases = [
        // Each cap reached exactly; each system's work starts afresh.
        (
            caps(v, v, 2 * v),
            vec![far.clone(), sow.clone()],
            none,
            [enabled, enabled, enabled],
        ),
        (
            caps(v - 1, wide, wide),
            vec![far.clone()],
            none,
            [limited, enabled, enabled],
        ),
        (
            caps(t, wide, wide),
            vec![tile.clone()],
            none,
            [enabled, enabled, enabled],
        ),
        (
            caps(t - 1, wide, wide),
            vec![tile.clone()],
            none,
            [limited, enabled, enabled],
        ),
        (
            caps(v + 1, wide, wide),
            vec![far.clone()],
            restage,
            [enabled, enabled, enabled],
        ),
        // Staging a plant as it was adds a visit; its committed record is visited and passed
        // over.
        (
            caps(v, wide, wide),
            vec![far.clone()],
            restage,
            [limited, enabled, enabled],
        ),
        // A system's calls share its cap; all systems share the session's.
        (
            caps(v, 2 * v - 1, wide),
            vec![far.clone(), far.clone()],
            none,
            [limited, enabled, enabled],
        ),
        (
            caps(v, v, 2 * v - 1),
            vec![far.clone(), sow],
            none,
            [enabled, limited, enabled],
        ),
        // Visits refused are never made, so they spend nothing: `far` is refused one past its
        // system's cap, and `sow`'s one-tile search spends exactly the rest of the session's.
        (
            caps(wide, v - 1, v - 1 + t),
            vec![
                far.clone(),
                Search {
                    system: "t.m:sow",
                    ..tile
                },
            ],
            none,
            [limited, enabled, enabled],
        ),
        // The session's work spans the tick's phases: `graze` runs as animals do, after `far`
        // spent the session's cap; and runs whole when the session has no cap.
        (
            caps(v, wide, v),
            vec![far.clone(), whole("t.m:graze")],
            none,
            [enabled, enabled, limited],
        ),
        (
            caps(wide, wide, wide),
            vec![far, whole("t.m:graze")],
            none,
            [enabled, enabled, enabled],
        ),
    ];
    for (caps, searches, batch, expected) in cases {
        let (statuses, fault) = run(caps, searches, batch);
        assert_eq!(statuses, expected, "{caps:?}: {fault}");
        let refused = expected.contains(&limited);
        assert_eq!(fault.contains("spatial work"), refused, "{caps:?}: {fault}");
    }
}
