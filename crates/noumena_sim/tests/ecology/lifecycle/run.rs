//! An equivalence fixture for v0.2's whole ecology, captured from the native rules: a garden of
//! grass and sixteen grazers, in view and out of it by turns, run for 6,000 ticks. Its records'
//! public fields are digested at checkpoints, so base rules, native or WASM, must reproduce
//! every growth, spread, death, meal, rest, birth and deadline, and every tie broken by ID.
use super::super::animals::founders;
use super::{garden, seed};
use bevy_math::IVec3;
use noumena_core::StateHasher;
use noumena_sim::ecology::{AnimalActivity, EcologyConfig, EcologyState, RequestedView};
use noumena_sim::run_tick;
use noumena_world::WorldGen;
use std::collections::BTreeSet;

/// Every record's public fields, in ID order: plants, then animals.
fn digest(state: &EcologyState) -> u64 {
    let mut h = StateHasher::new();
    let mut write = |numbers: &[u64]| numbers.iter().for_each(|&n| h.write_u64(n));
    let at = |p: IVec3| p.to_array().map(|c| i64::from(c) as u64);
    for (&id, p) in state.plants() {
        write(&[id, u64::from(p.species.0)]);
        write(&at(p.position));
        let growth = [p.biomass, p.growth_remainder].map(u64::from);
        write(&[growth[0], u64::from(p.age_ticks), growth[1]]);
        write(&[p.last_accounted, p.next_update]);
    }
    write(&[u64::MAX]);
    for (&id, a) in state.animals() {
        write(&[id, u64::from(a.species.0)]);
        write(&at(a.position));
        let activity = match a.activity {
            AnimalActivity::Wandering => 0,
            AnimalActivity::Resting => 1,
            AnimalActivity::Seeking(food) => 2 + food,
        };
        let needs = [a.hunger, a.fatigue, a.age_ticks].map(u64::from);
        write(&needs);
        write(&[a.reproduce_after, activity, a.last_accounted, a.next_update]);
    }
    h.finish()
}

#[test]
fn a_busy_garden_runs_as_v0_2_did_in_view_and_out_of_it() {
    garden_run(None);
}
#[test]
fn native_base_replays_the_v0_2_garden() {
    garden_run(Some(false));
}
#[test]
fn wasm_base_replays_the_v0_2_garden() {
    garden_run(Some(true));
}
fn garden_run(guest: Option<bool>) {
    let mut app = garden(EcologyConfig {
        initial_animals: 16,
        ..Default::default()
    });
    assert_eq!(seed(&mut app, 0), Ok(96));
    assert_eq!(founders(&mut app, 0).map(|report| report.placed), Ok(16));
    if let Some(guest) = guest {
        use noumena_mod_host::{
            package::Phase,
            runtime::{PackageRule, Runtime},
        };
        use noumena_sim::{ModPlugin, base_packages, install_mods};
        app.add_plugins(ModPlugin);
        let base = if guest {
            super::rules::wasm::rule()
        } else {
            PackageRule::Native(Box::new(noumena_base_rules::BaseRules))
        };
        let set = base_packages(&[]).unwrap();
        let runtime = Runtime::new(
            vec![("noumena.base".into(), base)],
            vec![
                ("noumena.base:plants".into(), Phase::Plants),
                ("noumena.base:animals".into(), Phase::Animals),
            ],
        )
        .unwrap();
        let faults = install_mods(app.world_mut(), runtime, std::sync::Arc::new(set)).unwrap();
        assert!(faults.is_empty(), "{faults:?}");
    }
    let config = &app.world().resource::<WorldGen>().config;
    let full = RequestedView::clipped(IVec3::ZERO, IVec3::MAX, config);
    let mut checkpoints = Vec::new();
    let (mut intervals, mut born, mut died, mut rested) = (BTreeSet::new(), 0, 0, false);
    for t in 1..=6000 {
        // In view for the first 1,500 ticks of every 3,000.
        let in_view = (t - 1) / 1500 % 2 == 0;
        app.insert_resource(if in_view {
            full
        } else {
            RequestedView::default()
        });
        let state = app.world().resource::<EcologyState>();
        let before: BTreeSet<u64> = state.animals().keys().copied().collect();
        assert!(run_tick(app.world_mut()));
        let state = app.world().resource::<EcologyState>();
        if guest.is_some() {
            let faults = &app.world().resource::<noumena_sim::ModDiagnostics>().0;
            assert!(faults.is_empty(), "tick {t}: {faults:?}");
        }
        let after: BTreeSet<u64> = state.animals().keys().copied().collect();
        born += after.difference(&before).count();
        died += before.difference(&after).count();
        for a in state.animals().values().filter(|a| a.last_accounted == t) {
            intervals.insert(a.next_update - t);
            rested |= a.activity == AnimalActivity::Resting;
        }
        if t % 1500 == 0 {
            let (plants, animals) = state.population_counts();
            checkpoints.push((t, plants, animals, state.last_id(), digest(state)));
        }
    }
    let expected = [
        (1500, 256, 32, 288, 0x068a_fdf7_8ff6_f361),
        (3000, 256, 32, 294, 0x9dde_9cc1_6588_0086),
        (4500, 256, 32, 351, 0xa55d_16fd_b97d_1e5c),
        (6000, 256, 32, 410, 0x2e91_3cd7_4603_2770),
    ];
    assert_eq!(checkpoints, expected);
    // What the run exercised: both tiers' deadlines, births, deaths and rest.
    assert_eq!(intervals, BTreeSet::from([4, 64]));
    assert_eq!((born, died, rested), (46, 30, true));
}
