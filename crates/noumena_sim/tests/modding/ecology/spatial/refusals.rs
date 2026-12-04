//! Searches the host refuses, each faulting the system that made it: one of a component that
//! holds no places, of edible animals, or within empty bounds.
use super::super::writes::{write, writer::ANIMAL, writer::PLANT};
use super::search::Search;
use crate::{disabled, status};
use bevy_math::IVec3;
use noumena_mod_sdk::{Bounds, FaultCode};
use noumena_sim::ModDiagnostics;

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
        let (app, _) = write(1, |_, writer, _| {
            *writer.searches.lock().unwrap() = vec![search];
            Vec::new()
        });
        assert_eq!(status(&app, "t.m:far"), disabled(code, 1), "{message}");
        let faults = &app.world().resource::<ModDiagnostics>().0;
        let fault = faults.back().map_or("", |fault| fault.message.as_str());
        assert!(fault.contains(message), "{message}: {fault}");
    }
}
