use super::bindings::InvocationData;
use noumena_mod_sdk::{FaultCode, HostError, HostResult, abi::Command, guest::Host};
use wasmtime::Store;

/// Trusted host-side adapter trait extending `Host` with candidate migration submission.
pub trait InvocationHost: Host {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()>;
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
