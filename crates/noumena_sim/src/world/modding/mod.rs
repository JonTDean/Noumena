//! Mods in the simulation. Before a tick mutates anything, its preparation plans every enabled
//! mod system read-only; their footprints join the tick's terrain admission, and plan faults
//! commit only once admission passes, so a refused tick changes nothing. Each phase's mod systems
//! then run in one exclusive system at the start of the matching [`WorldSet`], before the
//! engine's own systems there, with the engine containers leased to the runtime for that phase.
mod adapter;
mod preflight;

pub use adapter::{EngineAdapter, ModStorage};
pub(crate) use preflight::admit;

use crate::{SimSpeed, SimTickSchedule, StateHashAppExt, WorldSet};
use adapter::Lease;
use bevy_app::{App, Plugin};
use bevy_ecs::prelude::*;
use noumena_core::{SimTick, StateHasher};
use noumena_mod_host::{
    package::{PackageSet, Phase},
    runtime::{Diagnostic, PlanPass, PlannedTick, Runtime, RuntimeState},
};
use noumena_mod_sdk::FaultCode;
use std::{collections::VecDeque, sync::Arc};

/// Recent mod faults kept for reporting.
pub const MAX_MOD_DIAGNOSTICS: usize = 256;

/// Where each phase's mod systems run: just before the engine's own systems in that phase.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModSet {
    Plants,
    Animals,
    Liquids,
    Lifecycle,
}

/// The loaded mod runtime over its packages, the last tick whose plan it committed, and that
/// plan while its tick runs.
#[derive(Resource)]
pub struct ModRuntime {
    runtime: Runtime<EngineAdapter>,
    packages: Arc<PackageSet>,
    committed: Option<u64>,
    planned: Option<PlannedTick>,
}

impl ModRuntime {
    /// Committed package states and system statuses.
    pub fn state(&self) -> &RuntimeState {
        self.runtime.state()
    }
}

/// Recent mod faults, oldest first, at most [`MAX_MOD_DIAGNOSTICS`].
#[derive(Resource, Debug, Default)]
pub struct ModDiagnostics(pub VecDeque<Diagnostic>);

/// A watchdog stopped a mod invocation. Unlike fuel exhaustion that is not a deterministic
/// outcome, so the simulation pauses and the run must not be presented as a faithful replay.
#[derive(Resource, Clone, Debug)]
pub struct ModWatchdog(pub Diagnostic);

/// Adds mod scheduling. Mods take part once [`install_mods`] installs a runtime.
pub struct ModPlugin;

impl Plugin for ModPlugin {
    fn build(&self, app: &mut App) {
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
pub fn install_mods(
    world: &mut World,
    mut runtime: Runtime<EngineAdapter>,
    packages: Arc<PackageSet>,
) -> Vec<Diagnostic> {
    let tick = world.resource::<SimTick>().get();
    world.insert_resource(ModStorage::new(tick));
    let faults = {
        let mut lease = Lease::take(world, packages.clone(), tick, true);
        let faults = runtime.initialize(&mut lease.slot, tick);
        faults.expect("the leased host is in its slot")
    };
    let (committed, planned) = (None, None);
    world.insert_resource(ModRuntime {
        runtime,
        packages,
        committed,
        planned,
    });
    record(world, &faults);
    faults
}

/// Plans every enabled mod system for `tick`, or `None` without mods. A tick at or before the
/// last committed one is refused: mods resume only forward, so moving the clock back needs
/// them reinstalled.
pub(crate) fn plan(world: &mut World, tick: u64) -> Result<Option<PlanPass>, String> {
    let Some(mods) = world.get_resource::<ModRuntime>() else {
        return Ok(None);
    };
    if let Some(last) = mods.committed.filter(|&last| tick <= last) {
        return Err(format!(
            "mods last ran tick {last}; tick {tick} needs them reinstalled"
        ));
    }
    let pass = world.resource_scope(|world, mods: Mut<ModRuntime>| {
        let mut lease = Lease::take(world, mods.packages.clone(), tick, false);
        let pass = mods.runtime.plan(&mut lease.slot, tick);
        pass.expect("the leased host is in its slot")
    });
    Ok(Some(pass))
}

/// Commits an admitted plan: its faults disable their systems and its tick may run.
pub(crate) fn commit(world: &mut World, pass: PlanPass) {
    let (faults, tick) = (pass.faults().to_vec(), pass.tick());
    let mut mods = world.resource_mut::<ModRuntime>();
    let planned = mods.runtime.commit_plan(pass);
    mods.planned = Some(planned.expect("planning refuses ticks already committed"));
    mods.committed = Some(tick);
    record(world, &faults);
}

fn run_phase(world: &mut World, phase: Phase) {
    if !world.contains_resource::<ModRuntime>() {
        return;
    }
    let faults = world.resource_scope(|world, mut mods: Mut<ModRuntime>| {
        let ModRuntime {
            runtime,
            packages,
            planned,
            ..
        } = &mut *mods;
        let Some(planned) = planned.as_ref() else {
            return Vec::new();
        };
        let mut lease = Lease::take(world, packages.clone(), planned.tick(), true);
        let faults = runtime.run_phase(&mut lease.slot, planned, phase);
        faults.expect("each committed phase runs once, in order")
    });
    if phase == Phase::Lifecycle {
        world.resource_mut::<ModRuntime>().planned = None;
    }
    record(world, &faults);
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

/// Keeps `faults` for reporting. A watchdog fault also pauses the simulation.
fn record(world: &mut World, faults: &[Diagnostic]) {
    if let Some(fault) = faults.iter().find(|f| f.code == FaultCode::Watchdog) {
        world.insert_resource(ModWatchdog(fault.clone()));
        world.insert_resource(SimSpeed::Paused);
    }
    let mut kept = world.get_resource_or_init::<ModDiagnostics>();
    for fault in faults {
        if kept.0.len() == MAX_MOD_DIAGNOSTICS {
            kept.0.pop_front();
        }
        kept.0.push_back(fault.clone());
    }
}

/// Committed mod package states, system statuses and generic components.
fn hash_mods(world: &mut World, hash: &mut StateHasher) {
    let Some(mods) = world.get_resource::<ModRuntime>() else {
        return;
    };
    hash.write_bytes(&mods.state().fingerprint().to_le_bytes());
    let storage = world.resource::<ModStorage>();
    hash.write_bytes(&storage.components.fingerprint().to_le_bytes());
}
