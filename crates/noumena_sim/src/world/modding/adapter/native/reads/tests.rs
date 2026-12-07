use super::*;
use crate::ecology::{Animal as LiveAnimal, BaseSpecies, Plant as LivePlant};
use noumena_mod_sdk::{Bounds, abi::Records};
use std::cell::Cell;

#[test]
fn sparse_native_queries_visit_only_the_selected_deadline_or_chunk() {
    let set = crate::base_packages(&[]).unwrap();
    let registry = set.registry();
    let base = BaseSpecies::from_registry(registry).unwrap();
    let mut ecology = EcologyState::with_base(base);
    let population = 1024;
    for id in 1..=population {
        let position = IVec3::new(32 * id as i32, 0, 0);
        let next_update = if id == population { 1 } else { 100 };
        ecology.place_plant(
            id,
            LivePlant {
                species: base.grass,
                position,
                next_update,
                biomass: 1,
                growth_remainder: 0,
                age_ticks: 0,
                last_accounted: 0,
            },
        );
        ecology.place_animal(
            id + population,
            LiveAnimal {
                species: base.grazer,
                position,
                next_update,
                hunger: 0,
                fatigue: 0,
                age_ticks: 0,
                reproduce_after: 100,
                activity: AnimalActivity::Wandering,
                last_accounted: 0,
            },
        );
    }
    let point = Coord {
        x: 32 * population as i32,
        y: 0,
        z: 0,
    };
    let bounds = Bounds {
        min: point,
        max: Coord {
            x: point.x + 1,
            y: 1,
            z: 1,
        },
    };
    for (species, expected) in [(base.grass, population), (base.grazer, 2 * population)] {
        let component = registry.species(species).unwrap().component;
        for (due, bounds, ids) in [
            (Some(0), None, vec![]),
            (Some(1), None, vec![expected]),
            (None, Some(bounds), vec![expected]),
        ] {
            let visits = Cell::new(0);
            let page = query(
                Some(&ecology),
                None,
                registry,
                Query {
                    component,
                    after: EntityId::START,
                    limit: 1,
                    due,
                    bounds,
                },
                Some(&visits),
            )
            .unwrap();
            let result = Records::decode(&page.bytes).unwrap();
            assert_eq!(
                result.iter().map(|r| r.entity.get()).collect::<Vec<_>>(),
                ids
            );
            assert_eq!(page.next, None);
            assert!(
                visits.get() <= 2,
                "{component:?} {due:?} {bounds:?}: inspected {}",
                visits.get()
            );
        }
    }
}
