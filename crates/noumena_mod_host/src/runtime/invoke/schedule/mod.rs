//! The scheduler. Every active system runs in schedule order through its package's rule, native
//! or guest, inside one host transaction per invocation. Staged deltas and the returned package
//! state are committed only after the complete call succeeds; a fault discards the invocation,
//! disables that system, and leaves the package's committed state and every other system as
//! they were.
mod native;
mod restore;
mod rules;
mod state;

pub use rules::PackageRule;
use rules::{engine_error, invoke, occupied};
use state::PlanClock;
pub use state::{PlanPass, PlannedTick, RuntimeState, SystemStatus};

use crate::{
    package::Phase,
    runtime::{HostSlot, InvocationHost, InvocationMeta, invoke::classify::Diagnostic},
};
use noumena_mod_sdk::{FaultCode, HostResult, Rule};

/// An active system: its ID, the index of its package and its phase.
#[derive(PartialEq, Eq)]
struct Scheduled {
    id: String,
    owner: usize,
    phase: Phase,
}

/// A native rule supplied for a package that declares no server component.
pub type NativeRule = Box<dyn Rule + Send + Sync>;

pub struct Runtime<H: 'static> {
    /// Packages with a server rule, in dependency order.
    packages: Vec<(String, PackageRule<H>)>,
    /// Active systems in schedule order.
    systems: Vec<Scheduled>,
    state: RuntimeState,
    plans: PlanClock,
}

impl<H: InvocationHost + 'static> Runtime<H> {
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
    /// empty and disables all of its systems. The engine's own failure, as in every pass, is
    /// returned as an error at once: it disables nothing, and earlier invocations keep their
    /// commits.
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
                Err(failure) if failure.is_engine_failure() => return Err(engine_error(&failure)),
                Err(fault) => {
                    let owned: Vec<String> = (self.systems.iter())
                        .filter(|system| system.owner == index)
                        .map(|system| system.id.clone())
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
            .filter(|system| self.state.systems[&system.id] == SystemStatus::Enabled)
            .map(|system| {
                let (package, rule) = &self.packages[system.owner];
                (system.id.as_str(), package.as_str(), rule)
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
                Err(failure) if failure.is_engine_failure() => return Err(engine_error(&failure)),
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

    /// Runs one phase of the planned tick: its enabled systems in schedule order, each
    /// committing atomically or not at all. Each phase of the latest committed plan runs once, in
    /// [`Phase::ALL`] order; any other phase is a protocol error. An engine error stops the
    /// phase: systems run before it keep their commits and disables, but their faults are not
    /// returned, so a caller must discard the world, as on a host panic.
    pub fn run_phase(
        &mut self,
        slot: &mut HostSlot<H>,
        planned: &PlannedTick,
        phase: Phase,
    ) -> HostResult<Vec<Diagnostic>> {
        occupied(slot)?;
        self.plans.enter(planned, phase)?;
        let tick = planned.tick();
        let mut faults = Vec::new();
        for index in 0..self.systems.len() {
            let Scheduled { id, owner, .. } = &self.systems[index];
            if self.systems[index].phase != phase || self.state.systems[id] != SystemStatus::Enabled
            {
                continue;
            }
            let (package, rule) = &self.packages[*owner];
            let meta = InvocationMeta {
                package,
                system: id,
                tick,
            };
            let state = &self.state.packages[package];
            match invoke(slot, meta, true, |slot| rule.run(slot, meta, state)) {
                Ok(next) => {
                    self.state.packages.insert(package.clone(), next);
                }
                Err(failure) if failure.is_engine_failure() => return Err(engine_error(&failure)),
                Err(fault) => {
                    let id = id.clone();
                    self.disable(&id, fault.code, tick);
                    faults.push(fault);
                }
            }
        }
        Ok(faults)
    }

    /// Runs every phase of the planned tick in order.
    pub fn run(
        &mut self,
        slot: &mut HostSlot<H>,
        planned: PlannedTick,
    ) -> HostResult<Vec<Diagnostic>> {
        let mut faults = Vec::new();
        for phase in Phase::ALL {
            faults.extend(self.run_phase(slot, &planned, phase)?);
        }
        Ok(faults)
    }
}
