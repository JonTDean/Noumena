//! Mods search the ecology's records by place: a component's records inside a sphere and
//! bounds, in ID order and paged, edible plants apart. A search sees its own batch's staged
//! writes as later systems see them committed, and one malformed or working past its caps
//! faults its system.
mod overlay;
mod refusals;
pub mod search;

use super::ecology_app;
use super::writes::{
    AT, plants, write, write_in,
    writer::{ANIMAL, PLANT, animal_payload},
};
use crate::status;
use bevy_ecs::prelude::*;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, Coord};
use noumena_sim::{ModSet, SimTickSchedule, SpatialCaps};
use search::{Search, expected, near};

#[test]
fn searches_find_what_a_scan_of_every_record_would_in_id_order() {
    let mut scanned = Vec::new();
    let (app, writer) = write(AT, |ecology, writer, registry| {
        let [(_, first)] = plants(ecology, AT);
        let center = first.position;
        let west = Search {
            bounds: Bounds {
                max: Coord {
                    x: center.x,
                    ..Search::new(PLANT, center, 0).bounds.max
                },
                ..Search::new(PLANT, center, 0).bounds
            },
            ..Search::new(PLANT, center, 24)
        };
        let edible = Search {
            edible: true,
            ..Search::new(PLANT, center, 24)
        };
        let everywhere = Search {
            limit: 4096,
            ..Search::new(PLANT, center, u32::MAX)
        };
        // Bounds hold their least corner, on every axis: a plant on it is inside.
        let corner = Search {
            bounds: Bounds {
                min: Coord {
                    x: center.x,
                    y: center.y,
                    z: center.z,
                },
                ..Search::new(PLANT, center, 0).bounds
            },
            ..Search::new(PLANT, center, 24)
        };
        let sphere = Search::new(PLANT, center, 24);
        // Exactly a page: no cursor past it.
        let count = expected(&sphere, registry, ecology.plants().iter()).len() as u32;
        // Its own search, logging apart from the sphere's.
        let exact = Search {
            limit: count,
            ..Search::new(PLANT, center, 24)
        };
        let tile = Search::new(PLANT, center, 0);
        let plant_searches = [sphere, edible, west, everywhere, corner, exact, tile];
        for search in &plant_searches {
            scanned.push(expected(search, registry, ecology.plants().iter()));
        }
        let herd = (ecology.animals().iter()).filter(|(_, a)| near(a.position, center, 64));
        scanned.push(herd.map(|(&id, a)| (id, animal_payload(a))).collect());
        let animals = Search {
            limit: 4096,
            ..Search::new(ANIMAL, center, 64)
        };
        *writer.searches.lock().unwrap() = [plant_searches.to_vec(), vec![animals]].concat();
        Vec::new()
    });
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let searches = writer.searches.lock().unwrap().clone();
    for (search, scanned) in searches.iter().zip(&scanned) {
        assert_eq!(search.found(), *scanned);
        assert!(
            search.paged(),
            "a cursor only after a full page, with more to come"
        );
    }
    let [sphere, _, west, everywhere, corner, exact, tile, herd] = &scanned[..] else {
        panic!("eight searches")
    };
    assert!(sphere.len() > 3, "found over more than one page");
    assert!(west.len() < sphere.len(), "bounds clip the sphere");
    assert!(everywhere.len() > sphere.len() && !herd.is_empty());
    let centered = |found: &Vec<(u64, Vec<u8>)>| found.iter().any(|(id, _)| *id == tile[0].0);
    assert!(tile.len() == 1 && centered(corner) && !centered(west));
    assert_eq!(searches[5].pages(), [exact.len()], "one full page");
}

/// Leaves no spatial work to systems that read the caps after the plants' phase.
fn starve(mut caps: ResMut<SpatialCaps>) {
    let none = 0;
    *caps = SpatialCaps {
        call: none,
        system: none,
        session: none,
    };
}

fn restore(mut caps: ResMut<SpatialCaps>) {
    *caps = SpatialCaps::default();
}

#[test]
fn a_tick_holds_the_caps_read_as_its_plan_was_committed() {
    let mut app = ecology_app();
    let phases = (
        starve.after(ModSet::Plants).before(ModSet::Animals),
        restore.after(ModSet::Lifecycle),
    );
    app.add_systems(SimTickSchedule, phases);
    let (app, writer) = write_in(app, AT, |ecology, writer, _| {
        let [(_, first)] = plants(ecology, AT);
        let graze = Search {
            system: "t.m:graze",
            ..Search::new(PLANT, first.position, 24)
        };
        *writer.searches.lock().unwrap() = vec![graze];
        Vec::new()
    });
    assert_eq!(status(&app, "t.m:graze"), Some(SystemStatus::Enabled));
    assert!(!writer.searches.lock().unwrap()[0].found().is_empty());
}
