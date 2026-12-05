//! Native rules reach the host through [`NativeHost`], which applies what guest imports apply:
//! the shared request checks; the guest's call and transfer budget ([`CallBudget`]), with the
//! same canonical charges for input, each request and response, and the output; and a latch, so
//! the first host fault refuses every later call and fails the invocation even if the rule
//! ignores it. Commands arrive typed, so they are charged at their encoded frame length, then
//! checked as decoding a guest's frame checks them: their count, then their entity IDs.
mod host;
mod migration;
pub(super) use migration::migrate;

use crate::runtime::{
    CallBudget, HostSlot, InvocationHost, InvocationMeta,
    invoke::classify::{Diagnostic, check_input_state},
};
use noumena_mod_sdk::{
    Chunk, FaultCode, HostError, HostResult, Rule,
    abi::{Command, MAX_STATE_BYTES, commands_wire_len},
    guest::checks,
    schema::{encode_footprint, footprint_wire_len},
};
use std::{
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
};

pub(super) struct NativeHost<'h, H> {
    host: &'h mut H,
    latched: RefCell<Option<HostError>>,
    budget: RefCell<CallBudget>,
    in_host: Cell<bool>,
}

impl<H> NativeHost<'_, H> {
    fn admit(&self) -> HostResult<()> {
        assert!(!self.in_host.get(), "a native rule caught a host panic");
        if let Some(fault) = self.latched.borrow().clone() {
            return Err(fault);
        }
        let charged = self.budget.borrow_mut().charge_call();
        charged.map_err(|err| self.latch(err))
    }

    pub(super) fn charge(&self, len: usize) -> HostResult<()> {
        let charged = self.budget.borrow_mut().charge_bytes(len);
        charged.map_err(|err| self.latch(err))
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

    /// `before` checks and charges the request in the guest import's order, outside the host,
    /// so only a panic inside `call` counts as a host panic; `after` sizes the response.
    pub(super) fn read<T>(
        &self,
        before: impl FnOnce() -> HostResult<()>,
        call: impl FnOnce(&H) -> HostResult<T>,
        after: impl FnOnce(&T) -> usize,
    ) -> HostResult<T> {
        self.admit()?;
        before().map_err(|err| self.latch(err))?;
        self.in_host.set(true);
        let value = self.settle(call(&*self.host), true)?;
        self.charge(after(&value))?;
        Ok(value)
    }

    /// Charges `commands` at their frame length and checks them as a decoded frame, then applies
    /// `check`, all outside the host.
    pub(super) fn write<T>(
        &mut self,
        commands: &[Command<'_>],
        check: impl FnOnce() -> HostResult<()>,
        call: impl FnOnce(&mut H) -> HostResult<T>,
    ) -> HostResult<T> {
        self.admit()?;
        self.charge(commands_wire_len(commands))?;
        // What decoding the guest's frame enforces, then the import's own check.
        checks::commands(commands).map_err(|err| self.latch(err))?;
        check().map_err(|err| self.latch(err))?;
        self.in_host.set(true);
        let result = call(&mut *self.host);
        self.settle(result, false)
    }
}

/// Runs one native rule call against the slot's host, charging `input` bytes first and the
/// output (one call of `output` bytes) only on success, as a guest's publication is. A panic
/// inside the rule is a `Trap` fault; a panic inside the trusted host is an engine failure and
/// keeps unwinding, even when the rule caught it. As for a guest, a latched host fault outranks
/// whatever the rule then did, including a panic.
fn call<H: InvocationHost, T>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    phase: crate::runtime::PhaseKind,
    input: usize,
    rule: impl FnOnce(&mut NativeHost<'_, H>) -> HostResult<T>,
    output: impl FnOnce(&T) -> usize,
) -> Result<T, Diagnostic> {
    let host = (slot.as_mut()).expect("the host slot is occupied around every invocation");
    let mut budget = CallBudget::default();
    budget
        .charge_bytes(input)
        .map_err(|err| meta.host_fault(err))?;
    let mut native = NativeHost {
        host,
        latched: RefCell::new(None),
        budget: RefCell::new(budget),
        in_host: Cell::new(false),
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| rule(&mut native)));
    let trapped = outcome.is_err();
    let outcome = match outcome {
        Err(payload) if native.in_host.get() => resume_unwind(payload),
        _ if native.in_host.get() => panic!("a native rule caught a host panic"),
        Ok(outcome) => outcome,
        Err(_) => Err(HostError::new(FaultCode::Trap, "native rule panicked")),
    };
    let mut budget = native.budget.into_inner();
    if let Some(fault) = native.latched.into_inner() {
        native.host.observe(phase, &budget, None);
        return Err(meta.host_fault(fault));
    }
    let published = |value: &T| {
        budget.charge_call()?;
        budget.charge_bytes(output(value))
    };
    let result = match outcome {
        Ok(value) => match published(&value) {
            Ok(()) => Ok(value),
            Err(err) => Err(meta.host_fault(err)),
        },
        Err(error) if trapped => Err(meta.host_fault(error)),
        Err(mut error) => {
            let bytes = error.diagnostic().len();
            error.message.truncate(bytes);
            match budget.charge_diagnostic(bytes) {
                Ok(()) => Err(meta.claimed_fault(error)),
                Err(limit) => Err(meta.host_fault(limit)),
            }
        }
    };
    native.host.observe(phase, &budget, None);
    result
}

/// The bound a guest's `publish-state` applies.
fn checked_state(meta: InvocationMeta<'_>, state: Vec<u8>) -> Result<Vec<u8>, Diagnostic> {
    if state.len() > MAX_STATE_BYTES {
        return Err(meta.fault(FaultCode::Limit, "package state exceeds 1 MiB"));
    }
    Ok(state)
}

/// Initializes a native rule's package, charged and bounded as a guest's initialization is.
pub(super) fn initialize<H: InvocationHost>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    rule: &(dyn Rule + Send + Sync),
) -> Result<Vec<u8>, Diagnostic> {
    let state = call(
        slot,
        meta,
        crate::runtime::PhaseKind::Initialize,
        0,
        |h| rule.initialize(h),
        Vec::len,
    )?;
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
    let input = meta.system.len() + state.len();
    let plan = |h: &mut NativeHost<'_, H>| rule.plan(&*h, meta.system, state);
    let chunks = call(
        slot,
        meta,
        crate::runtime::PhaseKind::Plan,
        input,
        plan,
        |c| footprint_wire_len(c.len()),
    )?;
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
    let input = meta.system.len() + state.len();
    let run = |h: &mut NativeHost<'_, H>| rule.run(h, meta.system, state);
    let state = call(
        slot,
        meta,
        crate::runtime::PhaseKind::RunSystem,
        input,
        run,
        Vec::len,
    )?;
    checked_state(meta, state)
}
