//! The scheduler. Every active system runs in schedule order through its package's rule, native
//! or guest, inside one host transaction per invocation. Staged deltas and the returned package
//! state are committed only after the complete call succeeds; a fault discards the invocation,
//! disables that system, and leaves the package's committed state and every other system as
//! they were.
mod native;
mod rules;
mod state;

pub use rules::PackageRule;
use rules::{invoke, occupied};
use state::PlanClock;
pub use state::{PlanPass, PlannedTick, RuntimeState, SystemStatus};

use crate::{
    package::PackageSet,
    runtime::{
        CompiledMod, HostSlot, InvocationHost, InvocationMeta, SandboxEngine,
        invoke::classify::Diagnostic,
    },
};
use noumena_mod_sdk::{FaultCode, HostError, HostResult, Rule};
use std::collections::BTreeMap;

/// A native rule supplied for a package that declares no server component.
pub type NativeRule = Box<dyn Rule + Send + Sync>;

pub struct Runtime<H: 'static> {
    /// Packages with a server rule, in dependency order.
    packages: Vec<(String, PackageRule<H>)>,
    /// Active systems in schedule order, each with the index of its package.
    systems: Vec<(String, usize)>,
    state: RuntimeState,
    plans: PlanClock,
}

impl<H: InvocationHost + 'static> Runtime<H> {
    /// A runtime over `packages`, in dependency order with their rules, and the active
    /// `systems` in schedule order. Every system must belong to one of the packages.
    pub fn new(packages: Vec<(String, PackageRule<H>)>, systems: Vec<String>) -> HostResult<Self> {
        let mut state = RuntimeState::default();
        for (id, _) in &packages {
            if state.packages.insert(id.clone(), Vec::new()).is_some() {
                return Err(HostError::new(
                    FaultCode::Malformed,
                    "duplicate package rule",
                ));
            }
        }
        let mut scheduled = Vec::with_capacity(systems.len());
        for id in systems {
            let owner = id.split_once(':').map(|(namespace, _)| namespace);
            let Some(index) = packages.iter().position(|(p, _)| Some(p.as_str()) == owner) else {
                return Err(HostError::new(
                    FaultCode::Incompatible,
                    "system without a server rule",
                ));
            };
            if state
                .systems
                .insert(id.clone(), SystemStatus::Enabled)
                .is_some()
            {
                return Err(HostError::new(FaultCode::Malformed, "duplicate system"));
            }
            scheduled.push((id, index));
        }
        Ok(Self {
            packages,
            systems: scheduled,
            state,
            plans: PlanClock::default(),
        })
    }

    /// A runtime for a loaded package set: each package's declared server component, or the
    /// native rule supplied for it, scheduled in the set's order with replacements applied.
    pub fn from_package_set(
        engine: &SandboxEngine,
        set: &PackageSet,
        mut natives: BTreeMap<String, NativeRule>,
    ) -> HostResult<Self> {
        let mut packages = Vec::new();
        for id in set.package_order() {
            let package = set.package(id).expect("ordered package is loaded");
            let rule = match (natives.remove(id), &package.manifest().server) {
                (Some(_), Some(_)) => {
                    let msg = "package has both a server component and a native rule";
                    return Err(HostError::new(FaultCode::Incompatible, msg));
                }
                (Some(native), None) => PackageRule::Native(native),
                (None, Some(path)) => {
                    let bytes = package.file(path).expect("declared server file is loaded");
                    PackageRule::guest(&CompiledMod::compile(engine, bytes)?)?
                }
                (None, None) => continue,
            };
            packages.push((id.clone(), rule));
        }
        if !natives.is_empty() {
            let msg = "native rule for a package outside the set";
            return Err(HostError::new(FaultCode::Incompatible, msg));
        }
        Self::new(packages, set.systems().to_vec())
    }

    /// Committed package states and system statuses, read without invoking any rule.
    pub fn state(&self) -> &RuntimeState {
        &self.state
    }

    /// Disables an enabled system. The first fault's code and tick stand.
    fn disable(&mut self, system: &str, code: FaultCode, tick: u64) {
        let enabled = |status: &&mut SystemStatus| **status == SystemStatus::Enabled;
        if let Some(status) = self.state.systems.get_mut(system).filter(enabled) {
            *status = SystemStatus::Disabled { code, tick };
        }
    }

    /// Initializes every package in dependency order. A failure leaves that package's state
    /// empty and disables all of its systems.
    pub fn initialize(&mut self, slot: &mut HostSlot<H>, tick: u64) -> HostResult<Vec<Diagnostic>> {
        occupied(slot)?;
        let mut faults = Vec::new();
        for index in 0..self.packages.len() {
            let (package, rule) = &self.packages[index];
            let meta = InvocationMeta {
                package,
                system: "initialize",
                tick,
            };
            match invoke(slot, meta, true, |slot| rule.initialize(slot, meta)) {
                Ok(state) => {
                    self.state.packages.insert(package.clone(), state);
                }
                Err(fault) => {
                    let owned: Vec<String> = (self.systems.iter())
                        .filter(|(_, owner)| *owner == index)
                        .map(|(id, _)| id.clone())
                        .collect();
                    owned
                        .iter()
                        .for_each(|id| self.disable(id, fault.code, tick));
                    faults.push(fault);
                }
            }
        }
        Ok(faults)
    }

    fn enabled(&self) -> impl Iterator<Item = (&str, &str, &PackageRule<H>)> {
        self.systems
            .iter()
            .filter(|(id, _)| self.state.systems[id] == SystemStatus::Enabled)
            .map(|(id, index)| {
                let (package, rule) = &self.packages[*index];
                (id.as_str(), package.as_str(), rule)
            })
    }

    /// Plans every enabled system, read-only, from committed package state.
    pub fn plan(&self, slot: &mut HostSlot<H>, tick: u64) -> HostResult<PlanPass> {
        occupied(slot)?;
        let (footprints, faults) = (Vec::new(), Vec::new());
        let mut pass = PlanPass {
            footprints,
            faults,
            tick,
        };
        for (system, package, rule) in self.enabled() {
            let meta = InvocationMeta {
                package,
                system,
                tick,
            };
            let state = &self.state.packages[package];
            match invoke(slot, meta, false, |slot| rule.plan(slot, meta, state)) {
                Ok(chunks) => pass.footprints.push((system.to_owned(), chunks)),
                Err(fault) => pass.faults.push(fault),
            }
        }
        Ok(pass)
    }

    /// Disables every system whose plan faulted, and permits running that tick. Call only
    /// after terrain preflight has passed. A pass for a tick no later than the last committed
    /// plan is refused as an engine error.
    pub fn commit_plan(&mut self, pass: PlanPass) -> HostResult<PlannedTick> {
        let planned = self.plans.commit(pass.tick)?;
        for fault in &pass.faults {
            self.disable(&fault.system, fault.code, fault.tick);
        }
        Ok(planned)
    }

    /// Runs the planned tick: every enabled system in schedule order, each committing
    /// atomically or not at all.
    pub fn run(
        &mut self,
        slot: &mut HostSlot<H>,
        planned: PlannedTick,
    ) -> HostResult<Vec<Diagnostic>> {
        occupied(slot)?;
        self.plans.admit(&planned)?;
        let tick = planned.tick();
        let mut faults = Vec::new();
        for index in 0..self.systems.len() {
            let (system, owner) = &self.systems[index];
            if self.state.systems[system] != SystemStatus::Enabled {
                continue;
            }
            let (package, rule) = &self.packages[*owner];
            let meta = InvocationMeta {
                package,
                system,
                tick,
            };
            let state = &self.state.packages[package];
            match invoke(slot, meta, true, |slot| rule.run(slot, meta, state)) {
                Ok(next) => {
                    self.state.packages.insert(package.clone(), next);
                }
                Err(fault) => {
                    let system = system.clone();
                    self.disable(&system, fault.code, tick);
                    faults.push(fault);
                }
            }
        }
        Ok(faults)
    }
}
