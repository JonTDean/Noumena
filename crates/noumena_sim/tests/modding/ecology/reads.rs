//! Mods read the ecology's records through the public plant and animal schemas: every record of
//! a species bound to the component, in ID order, paged and filtered as generic records are.
use super::{
    ecology_app, install,
    reader::{READ_AT, Reader, Scan, animal_matches, coord, plant_matches},
};
use crate::ticks;
use noumena_mod_sdk::{Bounds, Coord};
use noumena_sim::ecology::{Animal, AnimalActivity, EcologyState};
use noumena_world::WorldGen;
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
    // The world's own habitat bounds every plant.
    let habitat = Scan {
        habitat: true,
        ..scan("noumena.base:plant", None, None)
    };
    // A deadline some plants meet and bounds around the first plant, filled in once installed.
    let (due_scan, near) = (Scan::default(), Scan::default());
    let scans = Arc::new(Mutex::new(vec![all, herd, due_scan, near, fern, habitat]));
    let world = Arc::new(Mutex::new(None));
    let reader = Reader {
        scans: scans.clone(),
        world: world.clone(),
    };
    install(&mut app, true, Some(Box::new(reader))).expect("installed");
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
        let mut scans = scans.lock().unwrap();
        scans[2] = scan("noumena.base:plant", Some(due), None);
        scans[3] = scan("noumena.base:plant", None, Some(bounds));
    }
    ticks(&mut app, 1);
    let scans = scans.lock().unwrap().clone();
    let [all, herd, due_scan, near, fern, habitat] = &scans[..] else {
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
    // Bounds the host gives are half-open like any, the habitat's included.
    let ecology = app.world().resource::<EcologyState>();
    let (config, edge) = (
        &app.world().resource::<WorldGen>().config,
        ecology.habitat(),
    );
    let edge = edge.expect("an established habitat");
    let levels = config.levels as i32;
    let (x, y, z) = (config.width as i32, config.depth as i32, levels);
    let world = world.lock().unwrap().expect("the world, as read");
    let origin = Coord { x: 0, y: 0, z: 0 };
    let max = Coord { x, y, z };
    assert_eq!(world.extent, Bounds { min: origin, max });
    let min = Coord {
        x: edge.min.x,
        y: edge.min.y,
        z: 0,
    };
    let max = Coord {
        x: edge.max.x + 1,
        y: edge.max.y + 1,
        z: levels,
    };
    assert_eq!(world.habitat, Some(Bounds { min, max }));
    assert!(
        habitat.ids().iter().eq(plants.keys()),
        "the habitat bounds every plant"
    );
}
