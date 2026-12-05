//! The combined seed-0 fixture, interrupted before the first scheduled transition. At tick
//! 64 every one of its staggered initial deadlines has arrived. Both backends must advance it
//! with the declared sandbox limits and return the same records.
#[path = "../ecology/lifecycle/rules/wasm.rs"]
mod wasm;
mod window;
use noumena_mod_host::runtime::StoreOptions;
use stats_alloc::{INSTRUMENTED_SYSTEM, StatsAlloc};
#[global_allocator]
static GLOBAL: &StatsAlloc<std::alloc::System> = &INSTRUMENTED_SYSTEM;
use bevy_app::App;
use bevy_ecs::prelude::Mut;
use noumena_core::SimTick;
use noumena_mod_host::{
    package::Phase,
    runtime::{PackageRule, Runtime},
};
use noumena_sim::{
    ModDiagnostics, ModPlugin, SimPlugin, TickPacing, WorldPlugin, base_packages,
    ecology::{EcologyConfig, EcologyPlugin, EcologyState, seed_animals, seed_habitat},
    install_mods, run_tick,
};
use noumena_world::{ChunkStore, WorldConfig};
use std::sync::Arc;

fn world(fuel: Option<u64>, completed: u64) -> App {
    let mut app = App::new();
    let cfg = EcologyConfig {
        habitat_side: 384,
        initial_plants: 50_000,
        initial_animals: 10_000,
        plants_per_chunk: 512,
        animals_per_chunk: 128,
        ..Default::default()
    };
    app.add_plugins((
        SimPlugin {
            seed: 0,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        WorldPlugin {
            seed: 0,
            config: WorldConfig::default(),
        },
        EcologyPlugin,
        ModPlugin,
    ));
    let mut life = EcologyState::default();
    app.world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            seed_habitat(
                world.resource(),
                &mut store,
                world.resource(),
                &cfg,
                &mut life,
                0,
            )
            .unwrap();
            seed_animals(
                world.resource(),
                &mut store,
                world.resource(),
                &cfg,
                &mut life,
                0,
            )
            .unwrap();
        });
    assert_eq!(life.population_counts(), (50_000, 10_000));
    assert!(life.plants().values().all(|p| p.next_update <= 64));
    assert!(life.animals().values().all(|a| a.next_update <= 64));
    app.insert_resource(life)
        .insert_resource(cfg)
        .insert_resource(SimTick(completed));
    let base = if fuel == Some(noumena_mod_host::runtime::INVOCATION_FUEL) {
        wasm::rule()
    } else if let Some(fuel) = fuel {
        let PackageRule::Guest(rule) = wasm::rule() else {
            unreachable!()
        };
        PackageRule::Guest(rule.with_options(StoreOptions {
            fuel,
            ..Default::default()
        }))
    } else {
        PackageRule::Native(Box::new(noumena_base_rules::BaseRules))
    };
    let packages = Arc::new(base_packages(&[]).unwrap());
    let runtime = Runtime::new(
        vec![("noumena.base".into(), base)],
        vec![
            ("noumena.base:plants".into(), Phase::Plants),
            ("noumena.base:animals".into(), Phase::Animals),
        ],
    )
    .unwrap();
    let faults = install_mods(app.world_mut(), runtime, packages).unwrap();
    assert!(faults.is_empty(), "{faults:?}");
    app.insert_resource(noumena_sim::ModProbe {
        allocation_counters: || {
            let s = INSTRUMENTED_SYSTEM.stats();
            (s.allocations, s.bytes_allocated)
        },
        observe: |system, phase, work| eprintln!("{system} {phase:?} {work:?}"),
    });
    app
}
fn synchronized(fuel: Option<u64>) -> Result<u64, String> {
    let guest = fuel.is_some();
    let mut app = world(fuel, 63);
    assert!(run_tick(app.world_mut()));
    let faults = &app.world().resource::<ModDiagnostics>().0;
    if !faults.is_empty() {
        return Err(format!("guest={guest}, {faults:?}"));
    }
    let life = app.world().resource::<EcologyState>();
    assert!(
        life.plants()
            .values()
            .all(|p| p.last_accounted == 64 && p.next_update > 64)
    );
    assert!(
        life.animals()
            .values()
            .all(|a| a.last_accounted == 64 && a.next_update > 64)
    );
    Ok(noumena_sim::world_state_hash(app.world_mut()))
}
#[test]
fn synchronized_sixty_thousand_records_use_the_same_limits_on_both_backends() {
    let native = synchronized(None);
    let wasm = synchronized(Some(noumena_mod_host::runtime::INVOCATION_FUEL));
    assert_eq!(native.unwrap(), wasm.unwrap());
}

#[test]
#[ignore = "diagnostic fuel measurement only, independently of the production acceptance test"]
fn measure_full_wasm_fuel_demand() {
    assert_eq!(
        synchronized(None).unwrap(),
        synchronized(Some(10_000_000_000)).unwrap()
    );
}
