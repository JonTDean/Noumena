//! Equivalence fixtures for v0.2's grazer needs, captured from the native rules so that base
//! rules, native or WASM, must reproduce them exactly: when a lone grazer rests and recovers,
//! when it starves and what the herd keeps after, and when a fed grazer bears young.
use super::{founders, garden, seed};
use crate::lifecycle::rules::Backend;
use bevy_app::App;
use bevy_math::IVec3;
use noumena_sim::{
    ecology::{Animal, AnimalActivity, EcologyConfig, EcologyState, RequestedView},
    run_tick,
};
use noumena_world::WorldGen;

/// Every chunk in view, so a grazer is due every four ticks after its first deadline.
fn in_view(app: &mut App) {
    let config = &app.world().resource::<WorldGen>().config;
    let full = RequestedView::clipped(IVec3::ZERO, IVec3::MAX, config);
    app.insert_resource(full);
}

/// A garden with no plants and one grazer, `1`, in view.
fn lone() -> (App, Animal) {
    let mut app = garden(EcologyConfig {
        initial_animals: 1,
        initial_plants: 0,
        ..Default::default()
    });
    seed(&mut app, 0).unwrap();
    founders(&mut app, 0).unwrap();
    in_view(&mut app);
    let founder = app.world().resource::<EcologyState>().animals()[&1];
    (app, founder)
}

/// Runs `app` until grazer `1` is gone: the tick of each change of activity, with the activity,
/// fatigue and hunger then; and the tick it died.
fn until_starved(app: &mut App) -> (Vec<(u64, AnimalActivity, u32, u32)>, u64) {
    let mut changes = Vec::new();
    let mut was = AnimalActivity::Wandering;
    for t in 1..=2000 {
        assert!(run_tick(app.world_mut()));
        let Some(a) = app
            .world()
            .resource::<EcologyState>()
            .animals()
            .get(&1)
            .copied()
        else {
            return (changes, t);
        };
        if a.activity != was {
            changes.push((t, a.activity, a.fatigue, a.hunger));
            was = a.activity;
        }
    }
    panic!("the grazer never starved");
}

#[test]
fn a_lone_grazer_rests_from_384_fatigue_and_recovers_four_a_tick() {
    let (mut app, founder) = lone();
    let start = (founder.hunger, founder.fatigue, founder.age_ticks);
    assert_eq!((start, founder.next_update), ((128, 0, 1258), 43));
    let (changes, _) = until_starved(&mut app);
    // Due at 43 and every four ticks after: 387 is the first at or past 384 fatigue. Resting
    // ends once recovery reaches zero, not at the threshold.
    use AnimalActivity::{Resting, Wandering};
    let expected = [
        (387, Resting, 387, 515),
        (487, Wandering, 0, 615),
        (871, Resting, 384, 999),
        (967, Wandering, 0, 1095),
        (1351, Resting, 384, 1479),
    ];
    assert_eq!(changes, expected);
}

#[test]
fn a_starved_herd_is_extinct_but_stays_seeded() {
    for backend in Backend::ALL {
        extinction(backend);
    }
}
fn extinction(backend: Backend) {
    let (mut app, _) = lone();
    backend.install(&mut app);
    let (_, died) = until_starved(&mut app);
    // Hunger 128 plus a tick each reaches 1,536 at 1,408; the next update is at 1,411.
    assert_eq!(died, 1411);
    let state = app.world().resource::<EcologyState>();
    assert_eq!(state.population_counts(), (0, 0));
    assert!(state.animals_seeded());
    assert_eq!(
        founders(&mut app, died),
        Err("animals already seeded".into())
    );
}

#[test]
fn a_fed_grazer_bears_one_young_of_its_species_once_every_condition_holds() {
    let mut app = garden(EcologyConfig {
        initial_animals: 1,
        ..Default::default()
    });
    let parent = u64::from(seed(&mut app, 0).unwrap()) + 1;
    founders(&mut app, 0).unwrap();
    in_view(&mut app);
    let species = app.world().resource::<EcologyState>().animals()[&parent].species;
    let born = (1..=2000).find(|_| {
        assert!(run_tick(app.world_mut()));
        app.world().resource::<EcologyState>().animals().len() > 1
    });
    assert_eq!(born, Some(971));
    let state = app.world().resource::<EcologyState>();
    let at = IVec3::new(28, 26, 25);
    let young = Animal {
        species,
        position: at,
        hunger: 64,
        fatigue: 0,
        age_ticks: 0,
        reproduce_after: 971 + 768,
        activity: AnimalActivity::Wandering,
        last_accounted: 971,
        next_update: 975,
    };
    assert_eq!(state.last_id(), 258);
    assert_eq!(state.animals().get(&258), Some(&young));
    // The parent ate to zero hunger, then paid 128 for the young and waits as long again.
    let after = Animal {
        hunger: 128,
        fatigue: 4,
        age_ticks: 2229,
        ..young
    };
    assert_eq!(state.animals().get(&parent), Some(&after));
}
