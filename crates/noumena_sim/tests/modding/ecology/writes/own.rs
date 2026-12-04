//! Mods read their own writes: a query in the invocation that staged them sees the ecology's
//! records as its transaction leaves them, in ID order, filtered and paged as any; and records
//! of a mod's own species and component, which the ecology then holds, charged to that mod.
use super::{
    plants, write,
    writer::{ANIMAL, PLANT, Write, animal_payload, plant_payload},
};
use crate::{ecology::reader::Scan, status};
use bevy_math::IVec3;
use noumena_mod_host::{runtime::SystemStatus, storage::RECORD_OVERHEAD_BYTES};
use noumena_mod_sdk::{Bounds, Coord, SpeciesId};
use noumena_sim::{
    ModStorage,
    ecology::{EcologyState, Plant},
};

/// The tile at `position`, as bounds.
fn tile(position: IVec3) -> Bounds {
    let [x, y, z] = position.to_array();
    let (min, max) = (
        Coord { x, y, z },
        Coord {
            x: x + 1,
            y: y + 1,
            z: z + 1,
        },
    );
    Bounds { min, max }
}

#[test]
fn mods_read_the_ecology_as_their_own_staged_writes_leave_it() {
    let scan = |bounds| Scan {
        bounds,
        ..Scan::new(PLANT)
    };
    let mut expected = None;
    let (app, writer) = write(1, |ecology, writer, registry| {
        // A plant moves onto the tile of one removed, a new one is sown where it stood, an
        // animal is despawned, and a bracken takes the place of another plant.
        let [(moved, a), (removed, b), (cleared, c)] = plants(ecology, 1);
        let species = SpeciesId(registry.id("t.m:bracken").expect("t.m's species"));
        let bracken = Plant { species, ..c };
        let (&despawned, _) = ecology.animals().iter().next().expect("founders");
        let (away, sown) = (
            Plant {
                position: b.position,
                ..a
            },
            a,
        );
        let new = ecology.last_id() + 1;
        let mut plants = ecology.plants().clone();
        plants.retain(|&id, _| id != removed && id != cleared);
        plants.extend([(moved, away), (new, sown)]);
        let mut animals = ecology.animals().clone();
        animals.remove(&despawned);
        let scans = [None, Some(tile(a.position)), Some(tile(b.position))].map(scan);
        let mut reads: Vec<_> = scans.into();
        reads.extend([Scan::new(ANIMAL), Scan::new("t.m:fern")]);
        *writer.reads.lock().unwrap() = reads;
        expected = Some((plants, animals, [new, moved], bracken));
        vec![
            Write::Put(moved, PLANT, plant_payload(&away)),
            Write::Remove(removed, PLANT),
            Write::Spawn(PLANT, plant_payload(&sown)),
            Write::Despawn(despawned),
            Write::Remove(cleared, PLANT),
            Write::Spawn("t.m:fern", plant_payload(&bracken)),
        ]
    });
    let (plants, animals, [new, moved], bracken) = expected.unwrap();
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let fern = new + 1;
    assert_eq!(writer.spawned.lock().unwrap()[..], [new, fern]);
    let reads = writer.reads.lock().unwrap().clone();
    let [all, left, entered, herd, ferns] = &reads[..] else {
        unreachable!()
    };
    let payloads: Vec<_> = plants
        .iter()
        .map(|(&id, p)| (id, plant_payload(p)))
        .collect();
    assert!(
        *all.found.lock().unwrap() == payloads,
        "every plant as staged, in ID order"
    );
    // The tile left holds only the plant sown there; the tile entered, only the plant moved in.
    assert_eq!((left.ids(), entered.ids()), (vec![new], vec![moved]));
    let payloads: Vec<_> = animals
        .iter()
        .map(|(&id, a)| (id, animal_payload(a)))
        .collect();
    assert!(
        *herd.found.lock().unwrap() == payloads,
        "no despawned animal"
    );
    assert!(reads.iter().all(Scan::paged_tightly));
    // The bracken reads as a fern only, is the ecology's after commit, and is charged to `t.m`.
    let found = ferns.found.lock().unwrap().clone();
    assert_eq!(found, [(fern, plant_payload(&bracken))]);
    let ecology = app.world().resource::<EcologyState>();
    assert_eq!(ecology.plants().get(&fern), Some(&bracken));
    let storage = &app.world().resource::<ModStorage>().components;
    assert_eq!(storage.package_bytes("t.m"), RECORD_OVERHEAD_BYTES + 40);
}
