//! Mods write the ecology's records through the public schemas, in the transactions that stage
//! any record: the ecology takes each in as its own, and any batch that would not suit it is
//! refused whole.
mod own;
mod refusals;
pub(super) mod writer;

use super::{ecology_app, install};
use crate::{status, ticks};
use bevy_app::App;
use bevy_math::IVec3;
use noumena_mod_host::package::Registry;
use noumena_mod_host::{runtime::SystemStatus, storage::RECORD_OVERHEAD_BYTES};
use noumena_mod_sdk::EntityId;
use noumena_sim::ecology::{Animal, AnimalActivity, EcologyState, LifeId, Plant};
use noumena_sim::{ModRuntime, ModStorage};
use writer::{ANIMAL, PLANT, Write, Writer, animal_payload, plant_payload};

/// Installs a writer and runs to the tick `at`. Gives `script` the ecology as that tick begins,
/// the writer and the registry, for the batch it submits; then runs the tick.
pub(super) fn write(
    at: u64,
    script: impl FnOnce(&EcologyState, &Writer, &Registry) -> Vec<Write>,
) -> (App, Writer) {
    write_in(ecology_app(), at, script)
}

/// Writes as [`write`] does, in `app`.
pub(super) fn write_in(
    mut app: App,
    at: u64,
    script: impl FnOnce(&EcologyState, &Writer, &Registry) -> Vec<Write>,
) -> (App, Writer) {
    let writer = Writer {
        at,
        ..Writer::default()
    };
    install(&mut app, true, Some(Box::new(writer.clone()))).expect("installed");
    ticks(&mut app, at - 1);
    let world = app.world();
    let registry = world.resource::<ModRuntime>().packages().registry();
    let batch = script(world.resource::<EcologyState>(), &writer, registry);
    *writer.batch.lock().unwrap() = batch;
    ticks(&mut app, 1);
    (app, writer)
}

/// The first `N` plants not yet due at `tick`, with their IDs: a write then may keep their
/// deadlines.
pub(super) fn plants<const N: usize>(ecology: &EcologyState, tick: u64) -> [(LifeId, Plant); N] {
    let plants = ecology.plants().iter().map(|(&id, &plant)| (id, plant));
    plants
        .filter(|(_, plant)| plant.next_update > tick)
        .take(N)
        .collect::<Vec<_>>()
        .try_into()
        .expect("enough founders")
}

/// Whether the store accounts exactly the ecology's records, each charged at its schema size, and
/// `tagged` entities that live by mod components alone.
fn accounted_as(app: &App, tagged: usize) -> bool {
    let ecology = app.world().resource::<EcologyState>();
    let storage = &app.world().resource::<ModStorage>().components;
    let (plants, animals) = (ecology.plants().len(), ecology.animals().len());
    let bytes = plants * (RECORD_OVERHEAD_BYTES + 40) + animals * (RECORD_OVERHEAD_BYTES + 61);
    let live = storage.live_entity_count() == plants + animals + tagged;
    live && storage.package_bytes("noumena.base") == bytes
}

pub(super) const AT: u64 = 50;

#[test]
fn mods_write_ecology_records_that_the_ecology_then_runs_as_its_own() {
    // Every record written holds no food and waits two ticks for its update, so that nothing
    // touches it before the test reads it.
    let settle = |plant: Plant| Plant {
        biomass: 0,
        last_accounted: AT - 1,
        next_update: AT + 2,
        ..plant
    };
    let mut expected = None;
    let (mut app, writer) = write(AT, |ecology, _, _| {
        let [(fed, a), (cleared, b), (traded, c)] = plants(ecology, AT);
        let (&grazer, &animal) = ecology.animals().iter().next().expect("founders");
        let (fed_plant, sown) = (
            settle(a),
            settle(Plant {
                position: b.position,
                ..a
            }),
        );
        let turned = Animal {
            position: c.position,
            activity: AnimalActivity::Resting,
            last_accounted: AT - 1,
            next_update: AT + 2,
            ..animal
        };
        expected = Some((
            ecology.last_id(),
            [fed, cleared, traded, grazer],
            (fed_plant, sown, turned),
        ));
        // A plant replaced in place; one removed, its note keeping its entity, and another sown
        // on its tile; an animal despawned; and a plant's entity, noted, turned into an animal.
        vec![
            Write::Put(fed, PLANT, plant_payload(&fed_plant)),
            Write::Put(cleared, "t.m:note", vec![1; 8]),
            Write::Remove(cleared, PLANT),
            Write::Spawn(PLANT, plant_payload(&sown)),
            Write::Despawn(grazer),
            Write::Put(traded, "t.m:note", vec![1; 8]),
            Write::Remove(traded, PLANT),
            Write::Put(traded, ANIMAL, animal_payload(&turned)),
        ]
    });
    let (last, [fed, cleared, traded, grazer], (fed_plant, sown, turned)) = expected.unwrap();
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let [new] = writer.spawned.lock().unwrap()[..] else {
        panic!("one spawn")
    };
    assert!(new > last, "a new ID, past every ecology ID");
    let ecology = app.world().resource::<EcologyState>();
    let (plants, animals) = (ecology.plants(), ecology.animals());
    assert_eq!(
        (plants.get(&fed), plants.get(&new)),
        (Some(&fed_plant), Some(&sown))
    );
    assert!(!plants.contains_key(&cleared) && !plants.contains_key(&traded));
    assert_eq!(animals.get(&traded), Some(&turned));
    assert!(!animals.contains_key(&grazer));
    // Each left the indexes it was in, and joined those it belongs in.
    assert!(
        !ecology.nearby_edible(fed_plant.position, 0).contains(&fed),
        "no food left"
    );
    assert!(ecology.nearby_animals(turned.position, 0).contains(&traded));
    let storage = &app.world().resource::<ModStorage>().components;
    let live = |raw| storage.is_live(EntityId::new(raw).unwrap());
    assert!(live(cleared) && !live(grazer) && live(traded) && live(new));
    assert!(
        accounted_as(&app, 1),
        "every record charged once, at its schema size"
    );
    // The ecology updates them at their deadlines, and never issues the ID a mod took.
    ticks(&mut app, 128);
    let ecology = app.world().resource::<EcologyState>();
    let accounted = |id| {
        let plant = ecology.plants().get(&id).map(|p| p.last_accounted);
        plant.or(ecology.animals().get(&id).map(|a| a.last_accounted))
    };
    assert!(
        [fed, new, traded]
            .map(accounted)
            .iter()
            .all(|&at| at > Some(AT - 1))
    );
    let born: Vec<_> = ecology
        .plants()
        .keys()
        .filter(|&&id| id > last && id != new)
        .collect();
    assert!(
        !born.is_empty() && born.iter().all(|&&id| id > new),
        "born after it"
    );
    let storage = &app.world().resource::<ModStorage>().components;
    assert!(
        storage.is_live(EntityId::new(cleared).unwrap()),
        "its note kept it"
    );
    assert!(accounted_as(&app, 1));
}

#[test]
fn plants_may_trade_tiles_in_one_batch() {
    let mut swapped = None;
    let (app, _) = write(1, |ecology, _, _| {
        let [(a, first), (b, second)] = plants(ecology, 1);
        swapped = Some([(a, second.position), (b, first.position)]);
        let moved = |plant: Plant, position: IVec3| plant_payload(&Plant { position, ..plant });
        vec![
            Write::Put(a, PLANT, moved(first, second.position)),
            Write::Put(b, PLANT, moved(second, first.position)),
        ]
    });
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let plants = app.world().resource::<EcologyState>().plants();
    for (id, position) in swapped.unwrap() {
        assert_eq!(plants[&id].position, position);
    }
}
