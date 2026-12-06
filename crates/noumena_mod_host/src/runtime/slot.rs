use super::{InvocationMeta, bindings::InvocationData};
use noumena_mod_sdk::{FaultCode, HostError, HostResult, abi::Command, guest::Host};
use wasmtime::Store;
use xxhash_rust::xxh3::Xxh3;

/// Deterministic host RNG derived from seed, package, system, tick, stream, and counter.
pub fn deterministic_random(
    seed: u64,
    package: &str,
    system: &str,
    tick: u64,
    stream: u64,
    counter: u64,
) -> u64 {
    let mut hash = Xxh3::new();
    hash.update(b"noumena:rng:1\0");
    hash.update(&seed.to_le_bytes());
    for text in [package, system] {
        hash.update(&(text.len() as u64).to_le_bytes());
        hash.update(text.as_bytes());
    }
    for n in [tick, stream, counter] {
        hash.update(&n.to_le_bytes());
    }
    hash.digest()
}

/// Trusted host-side adapter: the SDK `Host` plus candidate migration submission and one
/// transaction per invocation. The scheduler calls `begin` before each invocation; reads then see
/// committed data plus staged deltas, and `submit` only stages. Once the complete call has
/// succeeded, `validate` checks every staged delta and `commit` applies them all and cannot
/// fail. Any failure, or a panic while staged, calls `abort` instead, discarding every delta.
pub trait InvocationHost: Host {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()>;
    /// Successful fresh store setup and component instantiation, before entering guest code.
    fn instance_ready(&self) {}
    /// Optional host-side observer. The counters are observational and never part of mod state.
    fn observe(&self, _: super::PhaseKind, _: &super::CallBudget, _: Option<(u64, usize)>) {}
    fn begin(&mut self, meta: InvocationMeta<'_>);
    fn validate(&mut self) -> HostResult<()>;
    fn commit(&mut self);
    fn abort(&mut self);
}

/// Owned return slot ensuring engine resources are never lost across Wasmtime setup,
/// traps, cleanup failures, or unwinding.
#[derive(Debug)]
pub struct HostSlot<H> {
    host: Option<H>,
}

impl<H> HostSlot<H> {
    pub fn new(host: H) -> Self {
        Self { host: Some(host) }
    }

    pub fn empty() -> Self {
        Self { host: None }
    }

    pub fn is_occupied(&self) -> bool {
        self.host.is_some()
    }

    pub fn as_ref(&self) -> Option<&H> {
        self.host.as_ref()
    }

    pub fn as_mut(&mut self) -> Option<&mut H> {
        self.host.as_mut()
    }

    pub fn into_inner(self) -> Option<H> {
        self.host
    }

    pub(crate) fn take_checked(&mut self) -> HostResult<H> {
        self.host
            .take()
            .ok_or_else(|| HostError::new(FaultCode::Protocol, "host slot is empty"))
    }

    pub(crate) fn restore(&mut self, host: H) {
        self.host = Some(host);
    }
}

/// Drop-safe ownership transfer guard around `Store<InvocationData<H>>`.
pub(crate) struct StoreGuard<'slot, H: 'static> {
    slot: &'slot mut HostSlot<H>,
    store: Option<Store<InvocationData<H>>>,
}

impl<'slot, H: 'static> StoreGuard<'slot, H> {
    /// Attach `H` into an already-constructed `Store` whose `host` field is `None`.
    pub fn attach(
        slot: &'slot mut HostSlot<H>,
        mut store: Store<InvocationData<H>>,
    ) -> HostResult<Self> {
        let host = slot.take_checked()?;
        store.data_mut().host = Some(host);
        Ok(Self {
            slot,
            store: Some(store),
        })
    }

    pub fn store_mut(&mut self) -> &mut Store<InvocationData<H>> {
        self.store.as_mut().expect("active store guard")
    }

    /// Destroy the store, restore `H` into the caller's `HostSlot`, and return invocation state.
    /// `H` is restored before the store is torn down, so even a panic during teardown leaves
    /// the slot occupied.
    pub fn finish(mut self) -> InvocationData<H> {
        let mut store = self.store.take().expect("active store guard");
        if let Some(host) = store.data_mut().host.take() {
            self.slot.restore(host);
        }
        store.into_data()
    }
}

impl<H: 'static> Drop for StoreGuard<'_, H> {
    fn drop(&mut self) {
        if let Some(mut store) = self.store.take()
            && let Some(host) = store.data_mut().host.take()
        {
            self.slot.restore(host);
        }
    }
}
