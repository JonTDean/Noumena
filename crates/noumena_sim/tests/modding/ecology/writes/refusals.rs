//! Batches that would not suit the ecology are refused whole: a plant or animal outside the
//! habitat, accounted after its tick or due by it, or two plants on one tile; and every plant or
//! animal write before the ecology has a habitat. Records just inside each bound are taken.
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
use noumena_sim::ecology::{Animal, EcologyState, Habitat, LifeId, Plant};
use noumena_world::WorldConfig;

fn put(id: LifeId, plant: Plant) -> Write {
    Write::Put(id, PLANT, plant_payload(&plant))
}

/// The first plant not yet due, as `change` leaves it.
fn plant(ecology: &EcologyState, change: fn(Plant, Habitat) -> Plant) -> Vec<Write> {
    let [(id, plant)] = plants(ecology, 1);
    vec![put(id, change(plant, ecology.habitat().expect("seeded")))]
}

/// The first animal, as `change` leaves it.
fn animal(ecology: &EcologyState, change: fn(Animal, Habitat) -> Animal) -> Vec<Write> {
    let (&id, &animal) = ecology.animals().iter().next().expect("founders");
    let animal = change(animal, ecology.habitat().expect("seeded"));
    vec![Write::Put(id, ANIMAL, animal_payload(&animal))]
}

/// One level above the world's top.
fn above() -> i32 {
    WorldConfig::default().levels as i32
}

#[test]
fn batches_that_would_not_suit_the_ecology_are_refused_whole() {
    type Script = fn(&EcologyState) -> Vec<Write>;
    let note = || Write::Spawn("t.m:note", vec![0; 8]);
    let outside = "a record outside the habitat";
    let (accounted, due) = (
        "a record accounted after the tick writing it",
        "a record due by the tick writing it",
    );
    let cases: [(&str, Script); 11] = [
        ("unissued seeking target", |e| {
            animal(e, |a, _| Animal {
                activity: noumena_sim::ecology::AnimalActivity::Seeking(u64::MAX),
                ..a
            })
        }),
        (outside, |e| {
            plant(e, |p, h| Plant {
                position: p.position.with_x(h.max.x + 1),
                ..p
            })
        }),
        (outside, |e| {
            plant(e, |p, h| Plant {
                position: p.position.with_x(h.min.x - 1),
                ..p
            })
        }),
        (outside, |e| {
            plant(e, |p, h| Plant {
                position: p.position.with_y(h.max.y + 1),
                ..p
            })
        }),
        (outside, |e| {
            plant(e, |p, _| Plant {
                position: p.position.with_z(above()),
                ..p
            })
        }),
        (outside, |e| {
            animal(e, |a, h| Animal {
                position: a.position.with_y(h.min.y - 1),
                ..a
            })
        }),
        (accounted, |e| {
            plant(e, |p, _| Plant {
                last_accounted: 2,
                ..p
            })
        }),
        (due, |e| {
            plant(e, |p, _| Plant {
                next_update: 1,
                ..p
            })
        }),
        (due, |e| {
            animal(e, |a, _| Animal {
                next_update: 1,
                ..a
            })
        }),
        ("two plants on one tile", |ecology| {
            let [(id, plant)] = plants(ecology, 1);
            let sown = Write::Spawn(PLANT, plant_payload(&plant));
            vec![Write::Remove(id, PLANT), sown.clone(), sown]
        }),
        ("a plant on an occupied tile", |ecology| {
            let [(_, plant)] = plants(ecology, 1);
            vec![Write::Spawn(PLANT, plant_payload(&plant))]
        }),
    ];
    for (message, script) in cases {
        let (app, _) = write(1, |ecology, _, _| [vec![note()], script(ecology)].concat());
        let refused = disabled(FaultCode::InvalidTransition, 1);
        assert_eq!(status(&app, "t.m:far"), refused, "{message}");
        let faults = &app.world().resource::<ModDiagnostics>().0;
        let named = faults.iter().any(|fault| fault.message.contains(message));
        assert!(named, "{message}");
        assert!(accounted_as(&app, 0), "nothing of the batch: {message}");
    }
}

#[test]
fn records_just_inside_each_bound_are_taken_and_run_at_their_deadlines() {
    let mut expected = None;
    let (mut app, _) = write(1, |ecology, _, _| {
        let [(id, plant), (_, food)] = plants(ecology, 1);
        let mut herd = ecology.animals().iter().map(|(&id, &animal)| (id, animal));
        let [(grazer, animal), (perched, other)] = [(); 2].map(|_| herd.next().expect("founders"));
        let habitat = ecology.habitat().expect("seeded");
        // Each is accounted at the tick writing it and due just after: a plant and an animal on
        // the habitat's corners at the top level, and an animal grazing on a plant's tile.
        let corner = Plant {
            position: habitat.max.extend(above() - 1),
            last_accounted: 1,
            next_update: 2,
            ..plant
        };
        let at = |position, animal| Animal {
            position,
            last_accounted: 1,
            next_update: 2,
            ..animal
        };
        let (mut grazing, mut perch) = (
            at(food.position, animal),
            at(habitat.min.extend(above() - 1), other),
        );
        // The generic target is issued later in this same batch. The other
        // target is an animal already alive when the transaction started.
        grazing.activity = noumena_sim::ecology::AnimalActivity::Seeking(ecology.last_id() + 1);
        perch.activity = noumena_sim::ecology::AnimalActivity::Seeking(grazer);
        expected = Some((id, corner, [(grazer, grazing), (perched, perch)]));
        vec![
            put(id, corner),
            Write::Put(grazer, ANIMAL, animal_payload(&grazing)),
            Write::Put(perched, ANIMAL, animal_payload(&perch)),
            Write::Spawn("t.m:note", vec![0; 8]),
        ]
    });
    let (id, corner, animals) = expected.unwrap();
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let ecology = app.world().resource::<EcologyState>();
    assert_eq!(ecology.plants().get(&id), Some(&corner));
    for (id, animal) in animals {
        assert_eq!(ecology.animals().get(&id), Some(&animal));
    }
    // The next tick prepares for them and runs them, unless their rules end them.
    ticks(&mut app, 1);
    let ecology = app.world().resource::<EcologyState>();
    let plant = ecology.plants().get(&id).map(|p| p.last_accounted);
    let animals = animals.map(|(id, _)| ecology.animals().get(&id).map(|a| a.last_accounted));
    assert!(
        [plant]
            .into_iter()
            .chain(animals)
            .all(|at| at.is_none_or(|at| at == 2))
    );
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
