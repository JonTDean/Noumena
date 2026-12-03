//! Batches that would not suit the ecology are refused whole: a record outside the habitat,
//! accounted after its tick or due by it, or two plants on one tile; and every plant or animal
//! write before the ecology has a habitat. Records just inside each bound are taken.
use super::{
    accounted_as, plants, write,
    writer::{ANIMAL, PLANT, Write, Writer, animal_payload, plant_payload},
};
use crate::ecology::{install, unseeded_app};
use crate::{disabled, status, ticks};
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::FaultCode;
use noumena_sim::ModDiagnostics;
use noumena_sim::ecology::{Animal, EcologyState, LifeId, Plant};
use noumena_world::WorldConfig;

fn put(id: LifeId, plant: Plant) -> Write {
    Write::Put(id, PLANT, plant_payload(&plant))
}

#[test]
fn batches_that_would_not_suit_the_ecology_are_refused_whole() {
    type Script = fn(&EcologyState) -> Vec<Write>;
    let note = || Write::Spawn("t.m:note", vec![0; 8]);
    let cases: [(&str, Script); 6] = [
        ("a record outside the habitat", |ecology| {
            let [(id, plant)] = plants(ecology);
            let beside = ecology.habitat().expect("seeded").max.x + 1;
            let position = IVec3::new(beside, plant.position.y, plant.position.z);
            vec![put(id, Plant { position, ..plant })]
        }),
        ("a record outside the habitat", |ecology| {
            let [(id, plant)] = plants(ecology);
            let above = WorldConfig::default().levels as i32;
            let position = IVec3::new(plant.position.x, plant.position.y, above);
            vec![put(id, Plant { position, ..plant })]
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
        ("a record due by the tick writing it", |ecology| {
            let [(id, plant)] = plants(ecology);
            vec![put(
                id,
                Plant {
                    next_update: 1,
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

#[test]
fn records_just_inside_each_bound_are_taken() {
    let mut expected = None;
    let (app, _) = write(1, |ecology, _, _| {
        let [(id, plant), (_, food)] = plants(ecology);
        let (&grazer, &animal) = ecology.animals().iter().next().expect("founders");
        let habitat = ecology.habitat().expect("seeded");
        let top = WorldConfig::default().levels as i32 - 1;
        // Accounted at the tick writing it and due just after, in the habitat's last tile.
        let corner = Plant {
            position: IVec3::new(habitat.max.x, habitat.max.y, top),
            last_accounted: 1,
            next_update: 2,
            ..plant
        };
        // An animal grazes on a plant's tile.
        let grazing = Animal {
            position: food.position,
            last_accounted: 1,
            next_update: 2,
            ..animal
        };
        expected = Some(((id, corner), (grazer, grazing)));
        vec![
            put(id, corner),
            Write::Put(grazer, ANIMAL, animal_payload(&grazing)),
        ]
    });
    let ((id, corner), (grazer, grazing)) = expected.unwrap();
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let ecology = app.world().resource::<EcologyState>();
    assert_eq!(ecology.plants().get(&id), Some(&corner));
    assert_eq!(ecology.animals().get(&grazer), Some(&grazing));
}

#[test]
fn plant_and_animal_writes_are_unavailable_before_the_ecology_has_a_habitat() {
    let writer = Writer {
        at: 1,
        ..Writer::default()
    };
    let mut app = unseeded_app();
    let base = install(&mut app, true, Some(Box::new(writer.clone()))).expect("installed");
    let plant = Plant {
        species: base.grass,
        position: IVec3::new(0, 0, 0),
        biomass: 0,
        age_ticks: 0,
        growth_remainder: 0,
        last_accounted: 0,
        next_update: 9,
    };
    *writer.batch.lock().unwrap() = vec![Write::Spawn(PLANT, plant_payload(&plant))];
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), disabled(FaultCode::Unavailable, 1));
}
