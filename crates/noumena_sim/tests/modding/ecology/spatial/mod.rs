//! Mods search the ecology's records by place: a component's records inside a sphere and
//! bounds, in ID order and paged, edible plants apart. A search sees its own batch's staged
//! writes as later systems see them committed, and one malformed or working past its caps
//! faults its system.
mod refusals;
pub mod search;

use super::writes::{
    AT, plants, write,
    writer::{ANIMAL, PLANT, Write, animal_payload, plant_payload},
};
use crate::status;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, Coord};
use noumena_sim::{ModRuntime, ecology::Plant};
use search::{Search, expected, near};
use std::collections::BTreeMap;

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
        let plant_searches = [Search::new(PLANT, center, 24), edible, west, everywhere];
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
    }
    assert!(scanned[0].len() > 3, "found over more than one page");
    assert!(
        scanned[2].len() < scanned[0].len(),
        "bounds clip the sphere"
    );
    assert!(scanned[3].len() > scanned[0].len() && !scanned[4].is_empty());
}

#[test]
fn searches_see_their_own_staged_writes_as_later_systems_see_them_committed() {
    let (mut staged, mut sown) = (BTreeMap::new(), None);
    let radius = 24;
    let (app, writer) = write(AT, |ecology, writer, _| {
        let [(_, first)] = plants(ecology, AT);
        staged = ecology.plants().clone();
        let writable = |p: &Plant| p.next_update > AT;
        let inside = |p: &Plant| near(p.position, first.position, radius);
        let pick = |within: bool| {
            let found = (staged.iter()).filter(move |(_, p)| writable(p) && inside(p) == within);
            found.map(|(&id, &p)| (id, p)).collect::<Vec<_>>()
        };
        let (outside, within) = (pick(false), pick(true));
        // A plant moves in from outside, one inside leaves for its tile, one dies and a new one
        // is sown in its place, and one is grazed bare.
        let ((arriving, a), [(leaving, b), (dying, d), (grazed, c)]) =
            (outside[0], [within[0], within[1], within[2]]);
        let mut batch = Vec::new();
        let moves = [
            (
                arriving,
                Plant {
                    position: b.position,
                    ..a
                },
            ),
            (
                leaving,
                Plant {
                    position: a.position,
                    ..b
                },
            ),
            (grazed, Plant { biomass: 0, ..c }),
        ];
        for (id, plant) in moves {
            batch.push(Write::Put(id, PLANT, plant_payload(&plant)));
            staged.insert(id, plant);
        }
        let seedling = Plant {
            position: d.position,
            ..first
        };
        batch.extend([
            Write::Remove(dying, PLANT),
            Write::Spawn(PLANT, plant_payload(&seedling)),
        ]);
        staged.remove(&dying);
        sown = Some(seedling);
        let search = |system, edible| Search {
            system,
            edible,
            ..Search::new(PLANT, first.position, radius)
        };
        let searches =
            ["t.m:far", "t.m:sow"].map(|system| [search(system, false), search(system, true)]);
        *writer.searches.lock().unwrap() = searches.concat();
        batch
    });
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(status(&app, "t.m:sow"), Some(SystemStatus::Enabled));
    let [spawned] = writer.spawned.lock().unwrap()[..] else {
        panic!("one plant sown")
    };
    staged.insert(spawned, sown.unwrap());
    let registry = app.world().resource::<ModRuntime>().packages().registry();
    let searches = writer.searches.lock().unwrap().clone();
    for search in &searches {
        assert_eq!(
            search.found(),
            expected(search, registry, staged.iter()),
            "{}",
            search.system
        );
    }
    let (all, edible) = (searches[0].found(), searches[1].found());
    assert!(all.iter().any(|(id, _)| *id == spawned) && edible.len() < all.len());
}
