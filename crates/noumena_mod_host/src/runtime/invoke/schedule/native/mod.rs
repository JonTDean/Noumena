//! Native rules reach the host through [`NativeHost`], which applies what guest imports apply:
//! the shared request checks, the per-invocation call count (the output counting as one call),
//! and a latch, so the first host fault refuses every later call and fails the invocation even
//! if the rule ignores it. Commands arrive typed, so there is no frame to decode; the
//! transaction enforces their count, as for guests.
//!
//! Not yet matched (a v0.3 Task 6 gate): the guest's transfer byte budget, 4 MiB per call and
//! 16 MiB per invocation, including the 4 MiB command-frame bound.
mod host;

use crate::runtime::{
    HostSlot, InvocationHost, InvocationMeta,
    invoke::classify::{Diagnostic, check_input_state},
};
use noumena_mod_sdk::{
    Chunk, FaultCode, HostError, HostResult, Rule,
    abi::{MAX_HOST_CALLS, MAX_STATE_BYTES},
    schema::encode_footprint,
};
use std::{
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
};

pub(super) struct NativeHost<'h, H> {
    host: &'h mut H,
    latched: RefCell<Option<HostError>>,
    calls: Cell<usize>,
    in_host: Cell<bool>,
}

impl<H> NativeHost<'_, H> {
    fn admit(&self) -> HostResult<()> {
        assert!(!self.in_host.get(), "a native rule caught a host panic");
        if let Some(fault) = self.latched.borrow().clone() {
            return Err(fault);
        }
        self.calls.set(self.calls.get() + 1);
        if self.calls.get() > MAX_HOST_CALLS {
            return Err(self.latch(HostError::new(FaultCode::Limit, "host call count")));
        }
        Ok(())
    }

    fn latch(&self, error: HostError) -> HostError {
        self.latched
            .borrow_mut()
            .get_or_insert_with(|| error.clone());
        error
    }

    /// As for guest imports, an `Unavailable` read is an ordinary outcome; every other read
    /// error, and every write error, latches.
    fn settle<T>(&self, result: HostResult<T>, read: bool) -> HostResult<T> {
        self.in_host.set(false);
        result.map_err(|err| match read && err.code == FaultCode::Unavailable {
            true => err,
            false => self.latch(err),
        })
    }

    /// Checks the rule's request outside the host, so only a panic inside `call` counts as a
    /// host panic.
    pub(super) fn read<T>(
        &self,
        check: impl FnOnce() -> HostResult<()>,
        call: impl FnOnce(&H) -> HostResult<T>,
    ) -> HostResult<T> {
        self.admit()?;
        check().map_err(|err| self.latch(err))?;
        self.in_host.set(true);
        self.settle(call(&*self.host), true)
    }

    pub(super) fn write<T>(&mut self, call: impl FnOnce(&mut H) -> HostResult<T>) -> HostResult<T> {
        self.admit()?;
        self.in_host.set(true);
        let result = call(&mut *self.host);
        self.settle(result, false)
    }
}

/// Runs one native rule call against the slot's host. A panic inside the rule is a `Trap`
/// fault; a panic inside the trusted host is an engine failure and keeps unwinding, even when
/// the rule caught it. As for a
/// guest, a latched host fault outranks whatever the rule then did, including a panic.
fn call<H: InvocationHost, T>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    rule: impl FnOnce(&mut NativeHost<'_, H>) -> HostResult<T>,
) -> Result<T, Diagnostic> {
    let host = (slot.as_mut()).expect("the host slot is occupied around every invocation");
    let mut native = NativeHost {
        host,
        latched: RefCell::new(None),
        calls: Cell::new(0),
        in_host: Cell::new(false),
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| rule(&mut native)));
    let outcome = match outcome {
        Err(payload) if native.in_host.get() => resume_unwind(payload),
        _ if native.in_host.get() => panic!("a native rule caught a host panic"),
        Ok(outcome) => outcome,
        Err(_) => Err(HostError::new(FaultCode::Trap, "native rule panicked")),
    };
    if let Some(fault) = native.latched.into_inner() {
        return Err(meta.host_fault(fault));
    }
    // The required output is one more host call, charged only on success, as a guest's
    // publication is: a rule that fails after its last allowed call keeps its own fault.
    match outcome {
        Ok(_) if native.calls.get() >= MAX_HOST_CALLS => {
            Err(meta.host_fault(HostError::new(FaultCode::Limit, "host call count")))
        }
        other => other.map_err(|err| meta.host_fault(err)),
    }
}

/// The bound a guest's `publish-state` applies.
fn checked_state(meta: InvocationMeta<'_>, state: Vec<u8>) -> Result<Vec<u8>, Diagnostic> {
    if state.len() > MAX_STATE_BYTES {
        return Err(meta.fault(FaultCode::Limit, "package state exceeds 1 MiB"));
    }
    Ok(state)
}

/// Initializes a native rule's package, bounded as a guest's initialization is.
pub(super) fn initialize<H: InvocationHost>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    rule: &(dyn Rule + Send + Sync),
) -> Result<Vec<u8>, Diagnostic> {
    let state = call(slot, meta, |h| rule.initialize(h))?;
    checked_state(meta, state)
}

/// Plans one native system. The footprint must meet the count and strict ordering a guest's
/// footprint decoding applies.
pub(super) fn plan<H: InvocationHost>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    rule: &(dyn Rule + Send + Sync),
    state: &[u8],
) -> Result<Vec<Chunk>, Diagnostic> {
    check_input_state(meta, state)?;
    let chunks = call(slot, meta, |h| rule.plan(&*h, meta.system, state))?;
    encode_footprint(&chunks).map_err(|err| meta.host_fault(err))?;
    Ok(chunks)
}

/// Runs one native system.
pub(super) fn run<H: InvocationHost>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    rule: &(dyn Rule + Send + Sync),
    state: &[u8],
) -> Result<Vec<u8>, Diagnostic> {
    check_input_state(meta, state)?;
    let state = call(slot, meta, |h| rule.run(h, meta.system, state))?;
    checked_state(meta, state)
}
