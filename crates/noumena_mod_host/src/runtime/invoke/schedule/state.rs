//! The scheduler's committed state: each package's opaque state and each system's status. Saves
//! persist it and hashes cover it; it is read without invoking any rule, and diagnostic text
//! never enters it. Also the planning pass and the token that lets its tick run.
use crate::runtime::invoke::classify::Diagnostic;
use noumena_mod_sdk::{Chunk, FaultCode};
use std::collections::BTreeMap;
use xxhash_rust::xxh3::Xxh3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemStatus {
    Enabled,
    /// Disabled by a deterministic fault with `code` in the invocation at `tick`.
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

/// One planning pass. Its faults take effect only through [`Runtime::commit_plan`](super::Runtime::commit_plan), once the
/// aggregate terrain preflight has passed.
#[derive(Debug)]
pub struct PlanPass {
    pub footprints: Vec<(String, Vec<Chunk>)>,
    pub faults: Vec<Diagnostic>,
    pub(super) tick: u64,
}

/// A tick whose plan faults are committed. Only [`Runtime::commit_plan`](super::Runtime::commit_plan) makes one, and
/// running consumes it, so no tick runs unplanned or twice.
#[derive(Debug)]
pub struct PlannedTick {
    pub(super) tick: u64,
}

impl PlannedTick {
    pub fn tick(&self) -> u64 {
        self.tick
    }
}
