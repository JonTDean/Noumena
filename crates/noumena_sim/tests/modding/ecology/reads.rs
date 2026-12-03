//! Mods read the ecology's records through the public plant and animal schemas: every record of
//! a species bound to the component, in ID order, paged and filtered as generic records are.
use super::{
    ecology_app, install,
    reader::{READ_AT, Reader, Scan, animal_matches, coord, plant_matches},
};
use crate::ticks;
use noumena_mod_sdk::{Bounds, Coord};
use noumena_sim::ecology::{Animal, AnimalActivity, EcologyState};
use std::sync::{Arc, Mutex};

#[test]
fn mods_read_every_bound_record_in_id_order_paged_and_filtered() {
    let mut app = ecology_app();
    let scan = |component, due, bounds| Scan {
        component,
        due,
        bounds,
        ..Scan::default()
    };
    let (all, herd) = (
        scan("noumena.base:plant", None, None),
        scan("noumena.base:animal", None, None),
    );
    // A plant-kind component no species is bound to has no records.
    let fern = scan("t.m:fern", None, None);
    // A deadline some plants meet and bounds around the first plant, filled in once installed.
    let (due_scan, near) = (Scan::default(), Scan::default());
    let scans = vec![all, herd, due_scan, near, fern];
    let reader = Arc::new(Mutex::new(scans));
    install(&mut app, true, Some(Box::new(Reader(reader.clone())))).expect("installed");
    // The records as the tick that reads them begins, after installing renumbered them.
    ticks(&mut app, READ_AT - 1);
    let ecology = app.world().resource::<EcologyState>();
    let (plants, animals) = (ecology.plants().clone(), ecology.animals().clone());
    let seeking = |animal: &Animal| matches!(animal.activity, AnimalActivity::Seeking(_));
    assert!(
        animals.values().any(seeking),
        "an animal's target reaches its record"
    );
    let mut deadlines: Vec<_> = plants.values().map(|plant| plant.next_update).collect();
    deadlines.sort_unstable();
    let due = deadlines[deadlines.len() / 2];
    let first = coord(plants.values().next().unwrap().position);
    let max = Coord {
        x: first.x + 8,
        y: first.y + 8,
        z: first.z + 1,
    };
    let bounds = Bounds { min: first, max };
    {
        let mut scans = reader.lock().unwrap();
        scans[2] = scan("noumena.base:plant", Some(due), None);
        scans[3] = scan("noumena.base:plant", None, Some(bounds));
    }
    ticks(&mut app, 1);
    let scans = reader.lock().unwrap().clone();
    let [all, herd, due_scan, near, fern] = &scans[..] else {
        unreachable!()
    };
    assert!(
        all.ids().iter().eq(plants.keys()),
        "every plant, in ID order, across pages"
    );
    let found = all.found.lock().unwrap();
    assert!(
        found
            .iter()
            .all(|(id, payload)| plant_matches(payload, &plants[id]))
    );
    assert!(herd.ids().iter().eq(animals.keys()));
    let found = herd.found.lock().unwrap();
    assert!(
        found
            .iter()
            .all(|(id, payload)| animal_matches(payload, &animals[id]))
    );
    let met = plants.iter().filter(|(_, plant)| plant.next_update <= due);
    let met: Vec<_> = met.map(|(id, _)| *id).collect();
    assert!(
        !met.is_empty() && met.len() < plants.len(),
        "the deadline splits them"
    );
    assert_eq!(due_scan.ids(), met);
    let inside = plants
        .iter()
        .filter(|(_, plant)| bounds.contains(coord(plant.position)));
    let inside: Vec<_> = inside.map(|(id, _)| *id).collect();
    assert!(
        !inside.is_empty() && inside.len() < plants.len(),
        "the bounds split them"
    );
    assert_eq!(near.ids(), inside);
    assert!(fern.ids().is_empty());
}
