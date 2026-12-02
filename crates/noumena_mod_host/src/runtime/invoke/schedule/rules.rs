//! One server rule per package, native or guest, behind the same phase calls and output bounds,
//! the host transaction each invocation runs in, and building a runtime from those rules.
use super::{NativeRule, PlanClock, Runtime, RuntimeState, Scheduled, SystemStatus, native};
use crate::{
    package::{PackageSet, Phase},
    runtime::{
        CompiledMod, HostSlot, InvocationHost, InvocationMeta, PreparedMod, SandboxEngine,
        bindings::server::build_server_linker,
        invoke::classify::{Diagnostic, check_input_state},
    },
};
use noumena_mod_sdk::{
    Chunk, FaultCode, HostError, HostResult, Rule, abi::MAX_STATE_BYTES, schema::encode_footprint,
};
use std::collections::BTreeMap;

/// A package's server rule.
pub enum PackageRule<H: 'static> {
    /// Trusted Rust built into the game, such as the base rules. It sees only the SDK `Host`.
    Native(Box<dyn Rule + Send + Sync>),
    /// A sandboxed component prepared against the host's linker.
    Guest(PreparedMod<H>),
}

/// The bound a guest's `publish-state` applies, for native output.
fn checked_state(meta: InvocationMeta<'_>, state: Vec<u8>) -> Result<Vec<u8>, Diagnostic> {
    if state.len() > MAX_STATE_BYTES {
        return Err(meta.fault(FaultCode::Limit, "package state exceeds 1 MiB"));
    }
    Ok(state)
}

/// The count and strict ordering a guest's `publish-plan` decoding applies, for native output.
fn checked_footprint(
    meta: InvocationMeta<'_>,
    chunks: Vec<Chunk>,
) -> Result<Vec<Chunk>, Diagnostic> {
    encode_footprint(&chunks).map_err(|err| meta.host_fault(err))?;
    Ok(chunks)
}

impl<H: InvocationHost + 'static> PackageRule<H> {
    /// A guest rule: `compiled` prepared once against this host's linker.
    pub fn guest(compiled: &CompiledMod) -> HostResult<Self> {
        let linker = build_server_linker::<H>(&compiled.engine.inner)?;
        compiled.prepare(&linker).map(Self::Guest)
    }

    pub(super) fn initialize(
        &self,
        slot: &mut HostSlot<H>,
        meta: InvocationMeta<'_>,
    ) -> Result<Vec<u8>, Diagnostic> {
        match self {
            Self::Guest(guest) => guest.invoke_initialize(slot, meta.package, meta.tick),
            Self::Native(rule) => {
                let state = native::call(slot, meta, |host| rule.initialize(host))?;
                checked_state(meta, state)
            }
        }
    }

    pub(super) fn plan(
        &self,
        slot: &mut HostSlot<H>,
        meta: InvocationMeta<'_>,
        state: &[u8],
    ) -> Result<Vec<Chunk>, Diagnostic> {
        match self {
            Self::Guest(guest) => {
                guest.invoke_plan(slot, meta.package, meta.system, meta.tick, state)
            }
            Self::Native(rule) => {
                check_input_state(meta, state)?;
                let chunks =
                    native::call(slot, meta, |host| rule.plan(&*host, meta.system, state))?;
                checked_footprint(meta, chunks)
            }
        }
    }

    pub(super) fn run(
        &self,
        slot: &mut HostSlot<H>,
        meta: InvocationMeta<'_>,
        state: &[u8],
    ) -> Result<Vec<u8>, Diagnostic> {
        match self {
            Self::Guest(guest) => guest.invoke_run(slot, meta, state),
            Self::Native(rule) => {
                check_input_state(meta, state)?;
                let state = native::call(slot, meta, |host| rule.run(host, meta.system, state))?;
                checked_state(meta, state)
            }
        }
    }
}

/// One invocation's host transaction. Dropped while open, as when a trusted host panics, it
/// aborts; it never commits on its own.
struct Staged<'s, H: InvocationHost> {
    slot: &'s mut HostSlot<H>,
    open: bool,
}

impl<H: InvocationHost> Drop for Staged<'_, H> {
    fn drop(&mut self) {
        if let Some(host) = self.slot.as_mut().filter(|_| self.open) {
            host.abort();
        }
    }
}

/// Runs `call` in a fresh transaction, committing it only when `commit` is set, the call
/// succeeded and the host validates every staged delta. Callers check the slot first, and every
/// invocation path returns the host to it, so a missing host here is an engine failure.
pub(super) fn invoke<H: InvocationHost, T>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    commit: bool,
    call: impl FnOnce(&mut HostSlot<H>) -> Result<T, Diagnostic>,
) -> Result<T, Diagnostic> {
    const OCCUPIED: &str = "the host slot is occupied around every invocation";
    slot.as_mut().expect(OCCUPIED).begin(meta);
    let mut staged = Staged { slot, open: true };
    let outcome = call(staged.slot);
    let host = staged.slot.as_mut().expect(OCCUPIED);
    let outcome = match outcome {
        Ok(out) if commit => (host.validate())
            .map(|()| out)
            .map_err(|err| meta.host_fault(err)),
        other => other,
    };
    // Until here, a panic (including in `validate`) aborts through the guard.
    staged.open = false;
    match outcome {
        Ok(_) if commit => host.commit(),
        _ => host.abort(),
    }
    outcome
}

/// An empty slot means the caller lost the host before scheduling: an engine failure, refused
/// before any rule runs, never recorded as a mod fault.
pub(super) fn occupied<H>(slot: &HostSlot<H>) -> HostResult<()> {
    match slot.is_occupied() {
        true => Ok(()),
        false => Err(HostError::new(FaultCode::Protocol, "host slot is empty")),
    }
}

impl<H: InvocationHost + 'static> Runtime<H> {
    /// A runtime over `packages`, in dependency order with their rules, and the active
    /// `systems` in schedule order. Every system must belong to one of the packages.
    pub fn new(
        packages: Vec<(String, PackageRule<H>)>,
        systems: Vec<(String, Phase)>,
    ) -> HostResult<Self> {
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
        for (id, phase) in systems {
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
            scheduled.push(Scheduled {
                id,
                owner: index,
                phase,
            });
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
        let systems = (set.systems().iter())
            .map(|id| (id.clone(), set.system(id).expect("scheduled system").phase))
            .collect();
        Self::new(packages, systems)
    }
}
