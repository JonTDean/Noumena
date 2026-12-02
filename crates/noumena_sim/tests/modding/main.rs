//! Mods in the simulation, through a native test mod over the engine adapter: systems run by
//! phase in each tick and commit into the hashed state; footprints join terrain admission; a
//! refused tick commits nothing; mods never resume behind their last tick; and a watchdog fault
//! pauses the simulation.
mod fixtures;

use bevy_app::App;
use bevy_math::IVec3;
use fixtures::{SEED, TestMod, app};
use noumena_core::SimTick;
use noumena_mod_host::{package::PackageSet, runtime::SystemStatus};
use noumena_mod_sdk::{
    Chunk, FaultCode,
    schema::{DefinitionKey, DefinitionKind},
};
use noumena_sim::ecology::{BaseSpecies, MEADOW_GRASS};
use noumena_sim::{
    ModDiagnostics, ModRuntime, ModStorage, ModWatchdog, SimSpeed, ViewChunks, WorldReadError,
    reset_clock, run_tick, world_state_hash,
};
use noumena_world::{ChunkCoord, ChunkStore};
use std::collections::BTreeMap;
use std::path::Path;

fn ticks(app: &mut App, count: u64) {
    for _ in 0..count {
        assert!(
            run_tick(app.world_mut()),
            "{:?}",
            app.world().get_resource::<WorldReadError>()
        );
    }
}

fn status(app: &App, system: &str) -> Option<SystemStatus> {
    app.world().resource::<ModRuntime>().state().system(system)
}

fn disabled(code: FaultCode, tick: u64) -> Option<SystemStatus> {
    Some(SystemStatus::Disabled { code, tick })
}

fn faults(app: &App) -> Vec<FaultCode> {
    let kept = &app.world().resource::<ModDiagnostics>().0;
    kept.iter().map(|fault| fault.code).collect()
}

#[test]
fn mod_systems_run_by_phase_each_tick_and_commit_into_the_hashed_state() {
    let run = |rule: TestMod| {
        let mut app = app(rule.clone());
        ticks(&mut app, 2);
        (app, rule.runs())
    };
    let (mut first, runs) = run(TestMod::default());
    for tick in [1, 2] {
        let systems: Vec<_> = (runs.iter())
            .filter(|(at, _)| *at == tick)
            .map(|(_, system)| system.as_str())
            .collect();
        assert_eq!(systems, ["t.m:far", "t.m:sow", "t.m:graze"], "tick {tick}");
    }
    let storage = first.world().resource::<ModStorage>();
    assert_eq!(storage.components.live_entity_count(), 2);
    let state = first.world().resource::<ModRuntime>().state();
    assert_eq!(
        state.package("t.m"),
        Some(&[1, 1, 101, 2, 2, 102][..]),
        "committed reads"
    );
    let (mut second, _) = run(TestMod::default());
    let hash = world_state_hash(first.world_mut());
    assert_eq!(hash, world_state_hash(second.world_mut()));
    // Component storage and system statuses each reach the hash.
    let quiet = TestMod {
        quiet: true,
        ..TestMod::default()
    };
    assert_ne!(hash, world_state_hash(run(quiet).0.world_mut()));
    let failing = TestMod {
        fail_run: Some(("t.m:graze", FaultCode::InvalidId)),
        ..TestMod::default()
    };
    let (mut third, _) = run(failing);
    assert_eq!(
        status(&third, "t.m:graze"),
        disabled(FaultCode::InvalidId, 1)
    );
    assert_eq!(faults(&third), [FaultCode::InvalidId]);
    assert_ne!(hash, world_state_hash(third.world_mut()));
}

#[test]
fn a_footprint_outside_the_world_disables_only_its_system() {
    let rule = TestMod {
        footprints: BTreeMap::from([
            ("t.m:far", vec![Chunk { x: 4, y: 0, z: 0 }]),
            ("t.m:sow", vec![Chunk { x: 3, y: 3, z: 0 }]),
        ]),
        ..TestMod::default()
    };
    let mut app = app(rule.clone());
    ticks(&mut app, 2);
    assert_eq!(status(&app, "t.m:far"), disabled(FaultCode::Footprint, 1));
    assert_eq!(status(&app, "t.m:sow"), Some(SystemStatus::Enabled));
    assert_eq!(faults(&app), [FaultCode::Footprint]);
    assert!(rule.runs().iter().all(|(_, system)| system != "t.m:far"));
    assert_eq!(rule.runs().len(), 4);
}

#[test]
fn a_tick_refused_at_admission_commits_no_plan_fault_and_runs_no_mod() {
    // The damaged chunk is required by the view, or by a mod footprint alone.
    for footprint in [false, true] {
        let footprints = match footprint {
            true => BTreeMap::from([("t.m:sow", vec![Chunk { x: 2, y: 2, z: 0 }])]),
            false => BTreeMap::new(),
        };
        let rule = TestMod {
            footprints,
            fail_plan: Some("t.m:far"),
            ..TestMod::default()
        };
        let mut app = app(rule.clone());
        let damaged = ChunkCoord(IVec3::new(2, 2, 0));
        if !footprint {
            app.world_mut()
                .resource_mut::<ViewChunks>()
                .0
                .insert(damaged);
        }
        let mut store = app.world_mut().resource_mut::<ChunkStore>();
        store.insert_loaded(damaged, noumena_world::Chunk::Compressed(vec![1, 2, 3]));
        store.settle(damaged);
        assert!(!run_tick(app.world_mut()), "footprint {footprint}");
        assert!(app.world().contains_resource::<WorldReadError>());
        assert_eq!(app.world().resource::<SimTick>().get(), 0);
        assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
        assert!(faults(&app).is_empty() && rule.runs().is_empty());
        let storage = app.world().resource::<ModStorage>();
        assert_eq!(storage.components.live_entity_count(), 0);
        let events = storage.events.current_tick();
        assert_eq!(events, 0, "planning never moves the event log");
    }
}

#[test]
fn a_terrain_write_faults_its_system_and_commits_none_of_its_batch() {
    let rule = TestMod {
        terraform: true,
        ..TestMod::default()
    };
    let mut app = app(rule);
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:sow"), disabled(FaultCode::Unavailable, 1));
    let storage = app.world().resource::<ModStorage>();
    assert_eq!(storage.components.live_entity_count(), 0, "nor its spawn");
}

#[test]
fn moving_the_clock_back_refuses_ticks_until_mods_are_reinstalled() {
    let rule = TestMod::default();
    let mut app = app(rule.clone());
    ticks(&mut app, 2);
    reset_clock(app.world_mut(), SEED, 1, SimSpeed::X1);
    assert!(!run_tick(app.world_mut()));
    let error = app.world().resource::<WorldReadError>();
    assert!(error.0.contains("reinstalled"), "{error:?}");
    assert_eq!(app.world().resource::<SimTick>().get(), 1);
    assert_eq!(rule.runs().len(), 6);
}

#[test]
fn a_watchdog_fault_disables_its_system_and_pauses_the_simulation() {
    let rule = TestMod {
        fail_run: Some(("t.m:graze", FaultCode::Watchdog)),
        ..TestMod::default()
    };
    let mut app = app(rule);
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:graze"), disabled(FaultCode::Watchdog, 1));
    let watchdog = app.world().resource::<ModWatchdog>();
    assert_eq!(watchdog.0.system, "t.m:graze");
    assert_eq!(*app.world().resource::<SimSpeed>(), SimSpeed::Paused);
}

#[test]
fn base_species_default_to_the_base_package_ids_by_stable_name() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let set = PackageSet::load(&[base]).expect("the base package");
    let species = |name: &str| {
        let key = DefinitionKey::Name(name.into());
        let found = set.registry().definitions(&[key], |_| None).ok()?;
        match found.into_iter().next()??.kind {
            DefinitionKind::Species(species) => Some(species.species.0),
            _ => None,
        }
    };
    assert_eq!(BaseSpecies::resolve(species), Ok(BaseSpecies::default()));
    let missing = BaseSpecies::resolve(|_| None).unwrap_err();
    assert!(missing.contains(MEADOW_GRASS), "{missing}");
}
