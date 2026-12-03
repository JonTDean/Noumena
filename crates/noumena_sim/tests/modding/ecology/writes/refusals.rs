//! Batches that would not suit the ecology are refused whole: a record outside the world or
//! accounted after its tick, or two plants on one tile.
use super::{
    accounted_as, plants, write,
    writer::{PLANT, Write, plant_payload},
};
use crate::{disabled, status};
use bevy_math::IVec3;
use noumena_mod_sdk::FaultCode;
use noumena_sim::ModDiagnostics;
use noumena_sim::ecology::{EcologyState, LifeId, Plant};

fn put(id: LifeId, plant: Plant) -> Write {
    Write::Put(id, PLANT, plant_payload(&plant))
}

#[test]
fn batches_that_would_not_suit_the_ecology_are_refused_whole() {
    type Script = fn(&EcologyState) -> Vec<Write>;
    let note = || Write::Spawn("t.m:note", vec![0; 8]);
    let cases: [(&str, Script); 4] = [
        ("a record outside the world", |ecology| {
            let [(id, plant)] = plants(ecology);
            vec![put(
                id,
                Plant {
                    position: IVec3::new(-1, 0, 0),
                    ..plant
                },
            )]
        }),
        ("a record accounted after the tick writing it", |ecology| {
            let [(id, plant)] = plants(ecology);
            vec![put(
                id,
                Plant {
                    last_accounted: 2,
                    ..plant
                },
            )]
        }),
        ("two plants on one tile", |ecology| {
            let [(id, plant)] = plants(ecology);
            let sown = Write::Spawn(PLANT, plant_payload(&plant));
            vec![Write::Remove(id, PLANT), sown.clone(), sown]
        }),
        ("a plant on an occupied tile", |ecology| {
            let [(_, plant)] = plants(ecology);
            vec![Write::Spawn(PLANT, plant_payload(&plant))]
        }),
    ];
    for (message, script) in cases {
        let (app, _) = write(1, |ecology, _, _| [vec![note()], script(ecology)].concat());
        let refused = disabled(FaultCode::InvalidTransition, 1);
        assert_eq!(status(&app, "t.m:far"), refused, "{message}");
        let faults = &app.world().resource::<ModDiagnostics>().0;
        assert!(
            faults.iter().any(|fault| fault.message.contains(message)),
            "{message}"
        );
        assert!(
            accounted_as(&app, 0),
            "nothing of the batch committed: {message}"
        );
    }
}
