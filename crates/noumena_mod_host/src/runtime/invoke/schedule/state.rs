//! The scheduler's committed state: each package's opaque state and each system's status. Saves
//! persist it and hashes cover it; it is read without invoking any rule, and diagnostic text
//! never enters it. Also the planning pass and the token that lets its tick run.
use crate::{
    package::Phase,
    runtime::{InvocationMeta, invoke::classify::Diagnostic},
};
use noumena_mod_sdk::{Chunk, FaultCode, HostError, HostResult};
use std::collections::BTreeMap;
use xxhash_rust::xxh3::Xxh3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemStatus {
    Enabled,
    /// Disabled by a fault with `code` in the invocation at `tick`. Every fault is
    /// deterministic except `Watchdog`, which the engine reports separately.
    Disabled {
        code: FaultCode,
        tick: u64,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuntimeState {
    pub(super) packages: BTreeMap<String, Vec<u8>>,
    pub(super) systems: BTreeMap<String, SystemStatus>,
}

impl RuntimeState {
    /// The committed state of a package with a server rule.
    pub fn package(&self, id: &str) -> Option<&[u8]> {
        self.packages.get(id).map(Vec::as_slice)
    }

    /// The status of an active (not replaced) system.
    pub fn system(&self, id: &str) -> Option<SystemStatus> {
        self.systems.get(id).copied()
    }

    pub fn systems(&self) -> impl Iterator<Item = (&str, SystemStatus)> {
        self.systems
            .iter()
            .map(|(id, status)| (id.as_str(), *status))
    }

    /// Canonical XXH3-128 digest over package states and system statuses, in ID order.
    pub fn fingerprint(&self) -> u128 {
        let mut hash = Xxh3::new();
        hash.update(b"noumena:runtime:1\0");
        let mut field = |bytes: &[u8]| {
            hash.update(&(bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
        };
        // Section counts keep the encoding unambiguous whatever the IDs contain.
        field(&(self.packages.len() as u64).to_le_bytes());
        for (id, state) in &self.packages {
            field(id.as_bytes());
            field(state);
        }
        field(&(self.systems.len() as u64).to_le_bytes());
        for (id, status) in &self.systems {
            field(id.as_bytes());
            let mut code = [0u8; 12];
            if let SystemStatus::Disabled { code: fault, tick } = status {
                code[..4].copy_from_slice(&(*fault as u32).to_le_bytes());
                code[4..].copy_from_slice(&tick.to_le_bytes());
            }
            field(&code);
        }
        hash.digest128()
    }
}

/// One planning pass, read-only. Its faults take effect only through
/// [`Runtime::commit_plan`](super::Runtime::commit_plan), once the aggregate terrain preflight
/// has passed.
#[derive(Debug)]
pub struct PlanPass {
    pub(super) footprints: Vec<(String, Vec<Chunk>)>,
    pub(super) faults: Vec<Diagnostic>,
    pub(super) tick: u64,
}

impl PlanPass {
    /// Each planned system's footprint, for the aggregate terrain preflight.
    pub fn footprints(&self) -> &[(String, Vec<Chunk>)] {
        &self.footprints
    }

    /// Each system whose plan faulted.
    pub fn faults(&self) -> &[Diagnostic] {
        &self.faults
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Rejects `system`'s footprint at admission, such as for a chunk outside the world or over
    /// the session's chunk cap. The system becomes a plan fault with `code`, which takes effect
    /// only when this pass is committed. False when `system` has no footprint in this pass.
    pub fn reject(&mut self, system: &str, code: FaultCode, message: &str) -> bool {
        let Some(index) = self.footprints.iter().position(|(id, _)| id == system) else {
            return false;
        };
        self.footprints.remove(index);
        let package = system
            .split_once(':')
            .map_or(system, |(package, _)| package);
        let tick = self.tick;
        let meta = InvocationMeta {
            package,
            system,
            tick,
        };
        self.faults.push(meta.fault(code, message));
        true
    }
}

/// Permission to run a tick whose plan is committed. Only
/// [`Runtime::commit_plan`](super::Runtime::commit_plan) makes one; the runtime that made it
/// records which of its phases have run.
#[derive(Debug)]
pub struct PlannedTick {
    tick: u64,
}

impl PlannedTick {
    pub fn tick(&self) -> u64 {
        self.tick
    }
}

/// The latest tick whose plan was committed, and how many of its phases have run. Plans commit
/// at most once per tick, in increasing tick order, and never over a plan partly run. Only the
/// latest committed plan may run, each of its phases once and in [`Phase::ALL`] order, so no tick
/// runs unplanned, twice or with a phase skipped.
#[derive(Debug, Default)]
pub(super) struct PlanClock {
    tick: Option<u64>,
    ran: usize,
}

impl PlanClock {
    pub(super) fn commit(&mut self, tick: u64) -> HostResult<PlannedTick> {
        if self.tick.is_some_and(|last| tick <= last) {
            return Err(HostError::new(FaultCode::Protocol, "stale plan pass"));
        }
        if (1..Phase::ALL.len()).contains(&self.ran) {
            return Err(HostError::new(
                FaultCode::Protocol,
                "the committed plan is partly run",
            ));
        }
        (self.tick, self.ran) = (Some(tick), 0);
        Ok(PlannedTick { tick })
    }

    /// Admits `phase` of `planned` if that plan is the latest and `phase` is its next phase.
    pub(super) fn enter(&mut self, planned: &PlannedTick, phase: Phase) -> HostResult<()> {
        if self.tick != Some(planned.tick) {
            return Err(HostError::new(FaultCode::Protocol, "superseded plan"));
        }
        if Phase::ALL.get(self.ran) != Some(&phase) {
            return Err(HostError::new(FaultCode::Protocol, "phase out of order"));
        }
        self.ran += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{BTreeMap, RuntimeState, SystemStatus};

    #[test]
    fn section_counts_separate_package_state_from_system_status() {
        // Without counts, a trailing package whose state is 12 zero bytes would hash like an
        // enabled system with the same ID.
        let state = |packages: &[(&str, &[u8])], systems: &[&str]| RuntimeState {
            packages: (packages.iter())
                .map(|(id, state)| (id.to_string(), state.to_vec()))
                .collect(),
            systems: (systems.iter())
                .map(|id| (id.to_string(), SystemStatus::Enabled))
                .collect::<BTreeMap<_, _>>(),
        };
        let one = state(&[("p", &[1]), ("q", &[0; 12])], &[]);
        let two = state(&[("p", &[1])], &["q"]);
        assert_ne!(one.fingerprint(), two.fingerprint());
    }
}
