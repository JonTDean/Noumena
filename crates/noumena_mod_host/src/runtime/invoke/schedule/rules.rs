//! One server rule per package, native or guest, behind the same phase calls and output bounds,
//! and the host transaction each invocation runs in.
use super::native;
use crate::runtime::{
    CompiledMod, HostSlot, InvocationHost, InvocationMeta, PreparedMod,
    bindings::server::build_server_linker,
    invoke::classify::{Diagnostic, check_input_state},
};
use noumena_mod_sdk::{
    Chunk, FaultCode, HostError, HostResult, Rule, abi::MAX_STATE_BYTES, schema::encode_footprint,
};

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
