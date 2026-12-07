//! Mods read the ecology's records through the public plant and animal schemas, as they plan
//! and as they run: every record of a species bound to the component, in ID order, paged and
//! filtered as generic records are, within bounds that are half-open like any.
use super::{
    ecology_app, install,
    reader::{READ_AT, Reader, Scan, animal_matches, coord, plant_matches},
};
use crate::ticks;
use bevy_app::App;
use bevy_math::IVec3;
use noumena_mod_sdk::{Bounds, Coord};
use noumena_sim::ecology::{Animal, AnimalActivity, EcologyState, Plant};
use noumena_world::WorldGen;
use std::collections::BTreeMap;

type Plants = BTreeMap<u64, Plant>;
type Animals = BTreeMap<u64, Animal>;

/// Installs `reader` and runs to the tick it reads at. Gives `scans` the records as that tick
/// begins, after installing renumbered them, for the scans it returns; then runs the tick.
fn read(
    reader: &Reader,
    scans: impl FnOnce(&Plants, &Animals) -> Vec<Scan>,
) -> (App, Plants, Animals) {
    let mut app = ecology_app();
    install(&mut app, true, Some(Box::new(reader.clone()))).expect("installed");
    ticks(&mut app, READ_AT - 1);
    let ecology = app.world().resource::<EcologyState>();
    let (plants, animals) = (ecology.plants().clone(), ecology.animals().clone());
    *reader.scans.lock().unwrap() = scans(&plants, &animals);
    ticks(&mut app, 1);
    (app, plants, animals)
}

#[test]
fn mods_read_every_bound_record_in_id_order_as_they_plan_and_run() {
    let reader = Reader {
        planned: Some(Scan::new("noumena.base:plant")),
        ..Reader::default()
    };
    // A plant-kind component whose species has no records yields none, and the world's own
    // habitat bounds every plant.
    let names = ["noumena.base:plant", "noumena.base:animal", "t.m:fern"];
    let habitat = Scan {
        habitat: true,
        ..Scan::new("noumena.base:plant")
    };
    let (app, plants, animals) = read(&reader, |_, _| {
        let mut scans: Vec<_> = names.map(Scan::new).into();
        scans.push(habitat);
        scans
    });
    let seeking = |animal: &Animal| matches!(animal.activity, AnimalActivity::Seeking(_));
    assert!(
        animals.values().any(seeking),
        "an animal's target reaches its record"
    );
    let scans = reader.scans.lock().unwrap().clone();
    let [all, herd, fern, habitat] = &scans[..] else {
        unreachable!()
    };
    for scan in [all, reader.planned.as_ref().unwrap()] {
        assert!(
            scan.ids().iter().eq(plants.keys()),
            "every plant, in ID order, across pages"
        );
        let found = scan.found.lock().unwrap();
        assert!(
            found
                .iter()
                .all(|(id, payload)| plant_matches(payload, &plants[id]))
        );
    }
    assert!(herd.ids().iter().eq(animals.keys()));
    let found = herd.found.lock().unwrap();
    assert!(
        found
            .iter()
            .all(|(id, payload)| animal_matches(payload, &animals[id]))
    );
    assert!(fern.ids().is_empty());
    assert!(scans.iter().all(Scan::paged_tightly));
    // Bounds the host gives are half-open like any, the habitat's included.
    let ecology = app.world().resource::<EcologyState>();
    let config = &app.world().resource::<WorldGen>().config;
    let edge = ecology.habitat().expect("an established habitat");
    let levels = config.levels as i32;
    let (x, y, z) = (config.width as i32, config.depth as i32, levels);
    let world = reader.world.lock().unwrap().expect("the world, as read");
    let origin = Coord { x: 0, y: 0, z: 0 };
    let max = Coord { x, y, z };
    assert_eq!(world.extent, Bounds { min: origin, max });
    let (min, max) = (edge.min, edge.max + 1);
    let min = Coord {
        x: min.x,
        y: min.y,
        z: 0,
    };
    let max = Coord {
        x: max.x,
        y: max.y,
        z: levels,
    };
    assert_eq!(world.habitat, Some(Bounds { min, max }));
    assert!(
        habitat.ids().iter().eq(plants.keys()),
        "the habitat bounds every plant"
    );
}

/// A deadline about half of `records` meet; the tile holding the first of them; and how many
/// that tile holds, to read them in one full page.
fn filters(records: impl Iterator<Item = (IVec3, u64)>) -> (u64, Bounds, u32) {
    let records: Vec<_> = records.collect();
    let mut deadlines: Vec<_> = records.iter().map(|&(_, due)| due).collect();
    deadlines.sort_unstable();
    let min = coord(records[0].0);
    let (x, y, z) = (min.x + 1, min.y + 1, min.z + 1);
    let bounds = Bounds {
        min,
        max: Coord { x, y, z },
    };
    let held = records
        .iter()
        .filter(|&&(p, _)| bounds.contains(coord(p)))
        .count();
    (deadlines[deadlines.len() / 2], bounds, held as u32)
}

#[test]
fn deadlines_and_bounds_filter_plants_and_animals_alike() {
    let reader = Reader::default();
    let mut chosen = Vec::new();
    let (_, plants, animals) = read(&reader, |plants, animals| {
        let plant = filters(plants.values().map(|p| (p.position, p.next_update)));
        let animal = filters(animals.values().map(|a| (a.position, a.next_update)));
        let mut scans = Vec::new();
        for (component, (due, bounds, held)) in [
            ("noumena.base:plant", plant),
            ("noumena.base:animal", animal),
        ] {
            chosen.push((due, bounds));
            scans.push(Scan {
                due: Some(due),
                ..Scan::new(component)
            });
            scans.push(Scan {
                bounds: Some(bounds),
                limit: Some(held),
                ..Scan::new(component)
            });
        }
        scans
    });
    let places = [
        plants
            .iter()
            .map(|(&id, p)| (id, p.position, p.next_update))
            .collect::<Vec<_>>(),
        animals
            .iter()
            .map(|(&id, a)| (id, a.position, a.next_update))
            .collect(),
    ];
    let scans = reader.scans.lock().unwrap().clone();
    for ((records, (due, bounds)), found) in places.iter().zip(chosen).zip(scans.chunks(2)) {
        let ids = |keep: &dyn Fn(IVec3, u64) -> bool| -> Vec<u64> {
            let kept = records.iter().filter(|&&(_, p, at)| keep(p, at));
            kept.map(|&(id, ..)| id).collect()
        };
        let met = ids(&|_, at| at <= due);
        let inside = ids(&|p, _| bounds.contains(coord(p)));
        for (scan, expected) in found.iter().zip([met, inside]) {
            assert!(
                !expected.is_empty() && expected.len() < records.len(),
                "a split"
            );
            assert_eq!(scan.ids(), expected);
            assert!(scan.paged_tightly());
        }
    }
}

#[test]
fn active_bounds_include_the_requested_chunk_margin_on_all_axes() {
    use noumena_sim::ecology::RequestedView;
    let reader = Reader::default();
    let mut app = ecology_app();
    let config = &app.world().resource::<WorldGen>().config;
    let tile = IVec3::new(33, 65, 17);
    let requested = RequestedView::clipped(tile, tile + 1, config);
    let levels = (config.levels as i32).min(48);
    app.insert_resource(requested);
    install(&mut app, true, Some(Box::new(reader.clone()))).unwrap();
    ticks(&mut app, READ_AT);
    let world = reader.world.lock().unwrap().unwrap();
    assert_eq!(
        world.active,
        Some(Bounds {
            min: Coord { x: 0, y: 32, z: 0 },
            max: Coord {
                x: 96,
                y: 128,
                z: levels
            }
        })
    );
}
