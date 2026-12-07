//! A search sees its own batch's staged writes as later systems see them committed: births,
//! moves, removals and despawns, edible membership, and only the species bound to its
//! component.
use super::super::writes::{
    AT, plants, write,
    writer::{ANIMAL, PLANT, Write, animal_payload, plant_payload},
};
use super::search::{Search, expected, near};
use crate::status;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::SpeciesId;
use noumena_sim::{
    ModRuntime,
    ecology::{Animal, Plant},
};
use std::collections::BTreeMap;

const FERN: &str = "t.m:fern";

#[test]
fn searches_see_their_own_staged_writes_as_later_systems_see_them_committed() {
    let (mut staged, mut herd, mut sown) = (BTreeMap::new(), BTreeMap::new(), Vec::new());
    let (radius, mut walker) = (24, 0);
    let (app, writer) = write(AT, |ecology, writer, registry| {
        let [(_, first)] = plants(ecology, AT);
        let center = first.position;
        (staged, herd) = (ecology.plants().clone(), ecology.animals().clone());
        let writable = |p: &Plant| p.next_update > AT;
        let inside = |p: &Plant| near(p.position, center, radius);
        let pick = |within: bool| {
            let found = (staged.iter()).filter(move |(_, p)| writable(p) && inside(p) == within);
            found.map(|(&id, &p)| (id, p)).collect::<Vec<_>>()
        };
        let (outside, within) = (pick(false), pick(true));
        // A plant moves in from outside, one inside leaves for its tile, one dies and a new one
        // is sown in its place, one is grazed bare, and a bracken, bound to `t.m:fern`, takes
        // the place of one despawned.
        let ((arriving, a), [(leaving, b), (dying, d), (grazed, c), (cleared, e)]) =
            (outside[0], [within[0], within[1], within[2], within[3]]);
        let mut batch = Vec::new();
        let (to_b, to_a) = (
            Plant {
                position: b.position,
                ..a
            },
            Plant {
                position: a.position,
                ..b
            },
        );
        for (id, plant) in [
            (arriving, to_b),
            (leaving, to_a),
            (grazed, Plant { biomass: 0, ..c }),
        ] {
            batch.push(Write::Put(id, PLANT, plant_payload(&plant)));
            staged.insert(id, plant);
        }
        let seedling = Plant {
            position: d.position,
            ..first
        };
        let species = SpeciesId(registry.id("t.m:bracken").expect("t.m's species"));
        let bracken = Plant { species, ..e };
        batch.extend([
            Write::Remove(dying, PLANT),
            Write::Spawn(PLANT, plant_payload(&seedling)),
            Write::Despawn(cleared),
            Write::Spawn(FERN, plant_payload(&bracken)),
        ]);
        staged.retain(|&id, _| id != dying && id != cleared);
        sown = vec![seedling, bracken];
        // An animal from beyond the sphere walks to its center.
        let beyond =
            |(_, a): &(&u64, &Animal)| a.next_update > AT && !near(a.position, center, radius);
        let (&id, animal) = herd
            .iter()
            .find(beyond)
            .expect("an animal beyond the sphere");
        let walked = Animal {
            position: center,
            ..*animal
        };
        batch.push(Write::Put(id, ANIMAL, animal_payload(&walked)));
        (walker, _) = (id, herd.insert(id, walked));
        let search = |system, component, edible| Search {
            system,
            edible,
            ..Search::new(component, center, radius)
        };
        let searches = ["t.m:far", "t.m:sow"].map(|system| {
            let plants = [false, true].map(|edible| search(system, PLANT, edible));
            [
                plants.to_vec(),
                vec![search(system, FERN, false), search(system, ANIMAL, false)],
            ]
            .concat()
        });
        *writer.searches.lock().unwrap() = searches.concat();
        batch
    });
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(status(&app, "t.m:sow"), Some(SystemStatus::Enabled));
    let [seedling, bracken] = writer.spawned.lock().unwrap()[..] else {
        panic!("a plant and a bracken sown")
    };
    staged.extend([seedling, bracken].into_iter().zip(sown));
    let registry = app.world().resource::<ModRuntime>().packages().registry();
    let searches = writer.searches.lock().unwrap().clone();
    let center = searches[0].center;
    for search in &searches {
        let found = match search.component {
            ANIMAL => (herd.iter())
                .filter(|(_, a)| near(a.position, center, radius))
                .map(|(&id, a)| (id, animal_payload(a)))
                .collect(),
            _ => expected(search, registry, staged.iter()),
        };
        assert_eq!(
            search.found(),
            found,
            "{} {}",
            search.system,
            search.component
        );
        assert!(search.paged(), "{} {}", search.system, search.component);
    }
    // Each system: plants, edible plants, ferns and animals.
    for found in searches
        .chunks(4)
        .map(|s| s.iter().map(Search::found).collect::<Vec<_>>())
    {
        let ids =
            |records: &Vec<(u64, Vec<u8>)>| records.iter().map(|(id, _)| *id).collect::<Vec<_>>();
        let (all, edible, ferns, animals) = (
            ids(&found[0]),
            ids(&found[1]),
            ids(&found[2]),
            ids(&found[3]),
        );
        assert!(all.contains(&seedling) && !all.contains(&bracken) && edible.len() < all.len());
        assert_eq!(ferns, [bracken]);
        assert!(animals.contains(&walker));
    }
}
