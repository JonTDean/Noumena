//! Mods read their own writes: a query in the invocation that staged them sees the ecology's
//! records as its transaction leaves them, in ID order, filtered and paged as any.
use super::{
    plants, write,
    writer::{ANIMAL, PLANT, Write, animal_payload, plant_payload},
};
use crate::{ecology::reader::Scan, status};
use bevy_math::IVec3;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, Coord};
use noumena_sim::ecology::Plant;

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
    let (app, writer) = write(1, |ecology, writer| {
        // A plant moves onto the tile of one removed, a new one is sown where it stood, and an
        // animal is despawned.
        let [(moved, a), (removed, b)] = plants(ecology);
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
        plants.remove(&removed);
        plants.extend([(moved, away), (new, sown)]);
        let mut animals = ecology.animals().clone();
        animals.remove(&despawned);
        let scans = [None, Some(tile(a.position)), Some(tile(b.position))].map(scan);
        let mut reads: Vec<_> = scans.into();
        reads.push(Scan::new(ANIMAL));
        *writer.reads.lock().unwrap() = reads;
        expected = Some((plants, animals, [new, moved]));
        vec![
            Write::Put(moved, PLANT, plant_payload(&away)),
            Write::Remove(removed, PLANT),
            Write::Spawn(PLANT, plant_payload(&sown)),
            Write::Despawn(despawned),
        ]
    });
    let (plants, animals, [new, moved]) = expected.unwrap();
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(writer.spawned.lock().unwrap()[..], [new]);
    let reads = writer.reads.lock().unwrap().clone();
    let [all, left, entered, herd] = &reads[..] else {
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
}
