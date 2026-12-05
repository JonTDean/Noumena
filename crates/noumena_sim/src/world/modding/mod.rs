//! Mods in the simulation. Before a tick mutates anything, its preparation plans every enabled
//! mod system read-only; their footprints join the tick's terrain admission, and plan faults
//! commit only once admission passes, so a refused tick changes nothing. Each phase's mod systems
//! then run in one exclusive system in its [`ModSet`], ordered just before the matching
//! [`WorldSet`], with the engine containers leased to the runtime for that phase.
mod adapter;
mod base;
pub use base::base_packages;
mod halt;
mod preflight;
pub mod session;

pub use adapter::{EngineAdapter, ModProbe, ModStorage, ModWork, PathCache, PathCaps, SpatialCaps};
pub use halt::{MAX_MOD_DIAGNOSTICS, ModDiagnostics, ModWatchdog, mods_halted};
pub(crate) use preflight::admit;

use crate::ecology::{BaseSpecies, EcologyState};
use crate::{SimTickSchedule, StateHashAppExt, WorldSet, tick::SimDriver};
use adapter::{Grant, Lease};
use bevy_app::{App, Plugin};
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use halt::record;
use noumena_core::{SimTick, StateHasher};
use noumena_mod_host::{
    package::{PackageSet, Phase},
    runtime::{Diagnostic, PlanPass, PlannedTick, Runtime, RuntimeState},
};
use noumena_mod_sdk::{HostError, SpeciesId};
use noumena_world::ChunkCoord;
use std::sync::Arc;

/// Where each phase's mod systems run: just before the engine's own systems in that phase.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModSet {
    Plants,
    Animals,
    Liquids,
    Lifecycle,
}

/// The loaded mod runtime over its packages, the clock epoch it was installed in, the only tick
/// it may plan next, and the committed plan while its tick runs.
#[derive(Resource)]
pub struct ModRuntime {
    runtime: Runtime<EngineAdapter>,
    packages: Arc<PackageSet>,
    epoch: u64,
    next: u64,
    planned: Option<PlannedTick>,
    identity: u128,
    /// What the committed plan grants its tick's systems.
    grant: Arc<Grant>,
}

impl ModRuntime {
    /// Committed package states and system statuses.
    pub fn state(&self) -> &RuntimeState {
        self.runtime.state()
    }

    /// The installed packages.
    pub fn packages(&self) -> &PackageSet {
        &self.packages
    }
}

/// Adds mod scheduling. Mods take part once [`install_mods`] installs a runtime.
pub struct ModPlugin;

impl Plugin for ModPlugin {
    fn build(&self, app: &mut App) {
        if app.world().contains_resource::<ModDiagnostics>() {
            return;
        }
        let order = (
            ModSet::Plants,
            WorldSet::Plants,
            ModSet::Animals,
            WorldSet::Animals,
            ModSet::Liquids,
            WorldSet::Liquids,
            ModSet::Lifecycle,
            WorldSet::Lifecycle,
        );
        app.init_resource::<ModDiagnostics>()
            .init_resource::<SpatialCaps>()
            .init_resource::<PathCaps>()
            .init_resource::<PathCache>()
            .configure_sets(SimTickSchedule, order.chain())
            .add_systems(
                SimTickSchedule,
                (
                    plants.in_set(ModSet::Plants),
                    animals.in_set(ModSet::Animals),
                    liquids.in_set(ModSet::Liquids),
                    lifecycle.in_set(ModSet::Lifecycle),
                ),
            )
            .add_state_hash_contributor("mods", hash_mods);
    }
}

/// Installs `runtime` over `packages` in a world with the simulation and world plugins, then
/// initializes every package at the current tick. Returns the initialization faults.
///
/// An ecology is first bound to the base species' IDs in `packages`' registry, which depend on
/// every package installed, and its records join the shared ID space and quotas. Refused,
/// changing nothing, if the base package is missing or the ecology holds another species.
///
/// # Panics
///
/// On the engine's own failure initializing a package, as a host panic would: by then the
/// world holds the ecology's rebinding and earlier packages' initial records, so it is to be
/// discarded, not saved or installed into again.
pub fn install_mods(
    world: &mut World,
    mut runtime: Runtime<EngineAdapter>,
    packages: Arc<PackageSet>,
) -> Result<Vec<Diagnostic>, String> {
    let tick = world.resource::<SimTick>().get();
    let mut storage = ModStorage::new(tick);
    adapter::declare(&mut storage, packages.registry());
    if let Some(mut ecology) = world.get_resource_mut::<EcologyState>() {
        let registry = packages.registry();
        let species = |name: &str| {
            (registry.id(name)).filter(|&id| registry.species(SpeciesId(id)).is_some())
        };
        ecology.rebind(BaseSpecies::resolve(species)?)?;
        adapter::register(&mut storage, &mut ecology, registry);
    }
    world.insert_resource(storage);
    let faults = {
        let grant = Arc::new(Grant::of(world, None));
        let mut lease = Lease::take(world, packages.clone(), tick, true, grant);
        let faults = runtime.initialize(&mut lease.slot, tick);
        faults.unwrap_or_else(|error| engine_failure("initializing", tick, &error))
    };
    session::mount(world, runtime, packages);
    record(world, &faults);
    Ok(faults)
}

/// Plans every enabled mod system for `tick`, or `None` without mods. `run_tick` refuses a
/// halted world first, so `tick` is always the one the mods continue from.
pub(crate) fn plan(world: &mut World, tick: u64) -> Option<PlanPass> {
    let mods = world.get_resource::<ModRuntime>()?;
    assert_eq!(tick, mods.next, "run_tick refuses halted mods first");
    let pass = world.resource_scope(|world, mods: Mut<ModRuntime>| {
        let mut lease = Lease::take(world, mods.packages.clone(), tick, false, Arc::default());
        let pass = mods.runtime.plan(&mut lease.slot, tick);
        pass.unwrap_or_else(|error| engine_failure("planning", tick, &error))
    });
    Some(pass)
}

/// Commits an admitted plan: its faults disable their systems and its tick may run.
pub(crate) fn commit(world: &mut World, pass: PlanPass) {
    let (faults, tick) = (pass.faults().to_vec(), pass.tick());
    let chunks = |chunks: &[noumena_mod_sdk::Chunk]| {
        let coord = |c: &noumena_mod_sdk::Chunk| ChunkCoord(IVec3::new(c.x, c.y, c.z));
        chunks.iter().map(coord).collect()
    };
    let footprints = pass.footprints().iter();
    let footprints = footprints.map(|(system, declared)| (system.clone(), chunks(declared)));
    let grant = Arc::new(Grant::of(world, Some(footprints.collect())));
    let mut mods = world.resource_mut::<ModRuntime>();
    mods.grant = grant;
    let planned = mods.runtime.commit_plan(pass);
    mods.planned = Some(planned.expect("the next tick's plan, with none partly run"));
    mods.next = tick.saturating_add(1);
    record(world, &faults);
}

fn run_phase(world: &mut World, phase: Phase) {
    let planned = world
        .get_resource::<ModRuntime>()
        .and_then(|mods| mods.planned.as_ref());
    let Some(tick) = planned.map(PlannedTick::tick) else {
        return;
    };
    let faults = world.resource_scope(|world, mut mods: Mut<ModRuntime>| {
        let ModRuntime {
            runtime,
            packages,
            planned,
            grant,
            ..
        } = &mut *mods;
        let planned = planned.as_ref().expect("a committed plan");
        let mut lease = Lease::take(world, packages.clone(), tick, true, grant.clone());
        let faults = runtime.run_phase(&mut lease.slot, planned, phase);
        faults.unwrap_or_else(|error| engine_failure("running", tick, &error))
    });
    if phase == Phase::Lifecycle {
        let mut mods = world.resource_mut::<ModRuntime>();
        (mods.planned, mods.grant) = (None, Arc::default());
    }
    record(world, &faults);
}

/// The engine's own failure while mods initialized or ran: its allocation failing, or a broken
/// invariant. It is no mod's fault and depends on the machine, so it fails the install or the
/// tick as a host panic does, and nothing of it is recorded.
fn engine_failure(doing: &str, tick: u64, error: &HostError) -> ! {
    panic!("engine error {doing} mods for tick {tick}: {error}")
}

fn plants(world: &mut World) {
    run_phase(world, Phase::Plants);
}

fn animals(world: &mut World) {
    run_phase(world, Phase::Animals);
}

fn liquids(world: &mut World) {
    run_phase(world, Phase::Liquids);
}

fn lifecycle(world: &mut World) {
    run_phase(world, Phase::Lifecycle);
}

/// Committed mod package states, system statuses and generic components.
fn hash_mods(world: &mut World, hash: &mut StateHasher) {
    let Some(mods) = world.get_resource::<ModRuntime>() else {
        return;
    };
    hash.write_bytes(&mods.identity.to_le_bytes());
    hash.write_bytes(&mods.state().fingerprint().to_le_bytes());
    let storage = world.resource::<ModStorage>();
    hash.write_bytes(&storage.events.fingerprint().to_le_bytes());
    let grass = world
        .get_resource::<session::WorldGrass>()
        .and_then(|g| g.0);
    hash.write_u64(u64::from(grass.is_some()));
    if let Some(g) = grass {
        for n in [
            u64::from(g.plant_interval),
            g.growth_ticks.into(),
            g.mature_biomass.into(),
            g.lifespan.into(),
        ] {
            hash.write_u64(n);
        }
    }
    hash.write_bytes(&storage.components.fingerprint().to_le_bytes());
}
