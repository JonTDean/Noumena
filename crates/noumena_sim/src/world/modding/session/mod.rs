//! Whole-session mod state at tick boundaries. Call these installers on a disposable candidate.
use super::*;
use crate::ecology::{EcologyConfig, MEADOW_GRASS};
use noumena_mod_host::{
    runtime::{NativeRule, SandboxEngine, SystemStatus},
    storage::EventLog,
};
use noumena_save::mods::{Envelope, GrassSettings};
use std::collections::BTreeMap;

/// An explicit legacy grass override, applied only to the base species. Other species continue
/// to use their own effective profiles.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct WorldGrass(pub Option<GrassSettings>);

pub fn grass_settings(c: &EcologyConfig) -> GrassSettings {
    GrassSettings {
        plant_interval: c.plant_interval.get(),
        growth_ticks: c.growth_ticks.get(),
        mature_biomass: c.mature_biomass.get(),
        lifespan: c.lifespan.get(),
    }
}

pub fn apply_grass(set: &mut PackageSet, grass: Option<GrassSettings>) -> Result<(), String> {
    if let Some(g) = grass {
        set.set_profile_parameters(
            MEADOW_GRASS,
            &[
                ("plant_interval", g.plant_interval.into()),
                ("growth_ticks", g.growth_ticks.into()),
                ("mature_biomass", g.mature_biomass.into()),
                ("lifespan", g.lifespan.into()),
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn selected_packages(world: &World) -> Result<PackageSet, String> {
    match world.get_resource::<ModRuntime>() {
        Some(m) => Ok(m.packages().clone()),
        None => base_packages(&[]).map_err(|e| e.to_string()),
    }
}

pub fn session_runtime(set: &PackageSet) -> Result<Runtime<EngineAdapter>, String> {
    let engine = SandboxEngine::new().map_err(|e| e.to_string())?;
    set.appearance_catalog()?;
    noumena_mod_host::runtime::CompiledClientMod::for_packages(&engine, set)?;
    let base = set.package("noumena.base").ok_or("missing base package")?;
    let mut natives = BTreeMap::new();
    if base.manifest().server.is_none() {
        natives.insert(
            "noumena.base".into(),
            Box::new(noumena_base_rules::BaseRules) as NativeRule,
        );
    }
    Runtime::from_package_set(&engine, set, natives).map_err(|e| e.to_string())
}

mod snapshot;
pub(super) use snapshot::hash_mods;
pub use snapshot::snapshot_mods;
pub fn initialize_session(
    world: &mut World,
    packages: Arc<PackageSet>,
    grass: Option<GrassSettings>,
) -> Result<(), String> {
    let runtime = session_runtime(&packages)?;
    let faults = install_mods(world, runtime, packages.clone())?;
    if let Some(first) = faults.first() {
        return Err(first.to_string());
    }
    snapshot::validate_candidate(world, packages.registry())?;
    world.insert_resource(WorldGrass(grass));
    Ok(())
}

pub fn restore_mods(
    world: &mut World,
    packages: Arc<PackageSet>,
    envelope: Envelope,
) -> Result<(), String> {
    let registry = packages.registry();
    let tick = world.resource::<SimTick>().get();
    let mut runtime = session_runtime(&packages)?;
    let migrating = packages.admit_saved_packages(&envelope.packages)?;
    let mut storage = ModStorage::new(tick);
    adapter::declare(&mut storage, registry);
    adapter::register(
        &mut storage,
        &mut world.resource_mut::<EcologyState>(),
        registry,
    );
    storage
        .components
        .advance_last_id(envelope.last_id)
        .map_err(|e| e.to_string())?;
    storage
        .components
        .restore_rows(registry, envelope.records, &migrating)?;
    storage.events = EventLog::restore(registry, tick, envelope.events)?;
    world.insert_resource(storage);
    {
        let grant = Arc::new(Grant::of(world, None));
        let mut lease = Lease::take(world, packages.clone(), tick, false, grant);
        runtime.restore_candidate(
            &mut lease.slot,
            &packages,
            &envelope.packages,
            &envelope.systems,
            tick,
            Some("noumena.base"),
        )?;
    }
    snapshot::validate_candidate(world, registry)?;
    let watchdogs = runtime
        .state()
        .systems()
        .filter_map(|(id, status)| match status {
            SystemStatus::Disabled {
                code: noumena_mod_sdk::FaultCode::Watchdog,
                tick,
            } => {
                let (owner, _) = id.split_once(':')?;
                Some(Diagnostic::new(
                    owner,
                    id,
                    tick,
                    noumena_mod_sdk::FaultCode::Watchdog,
                    "restored watchdog fault",
                ))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    mount(world, runtime, packages);
    world.insert_resource(WorldGrass(envelope.grass_override));
    record(world, &watchdogs);
    Ok(())
}

/// Unseeded simulation builders can receive world-local configuration before their first tick.
/// Install the embedded public rules only once, after those inputs exist.
pub fn ensure_base(world: &mut World) -> Result<(), String> {
    if world.contains_resource::<ModRuntime>() || !world.contains_resource::<EcologyState>() {
        return Ok(());
    }
    let mut set = base_packages(&[]).map_err(|e| e.to_string())?;
    let cfg = grass_settings(world.resource::<EcologyConfig>());
    let grass = (cfg != grass_settings(&EcologyConfig::default())).then_some(cfg);
    apply_grass(&mut set, grass)?;
    initialize_session(world, Arc::new(set), grass)
}
mod world;
pub use world::{admit_resume, candidate_world, planned_footprints, publish_candidate};

pub(super) fn mount(world: &mut World, runtime: Runtime<EngineAdapter>, packages: Arc<PackageSet>) {
    let tick = world.resource::<SimTick>().get();
    let identity = packages.identity();
    let epoch = world.resource::<SimDriver>().epoch();
    let (next, planned) = (tick.saturating_add(1), None);
    world.remove_resource::<WorldGrass>();
    world.remove_resource::<ModWatchdog>();
    world.insert_resource(ModDiagnostics::default());
    world.insert_resource(ModRuntime {
        runtime,
        packages,
        identity,
        epoch,
        next,
        planned,
        grant: Arc::default(),
    });
}

mod reload;
pub use reload::reload_code;
