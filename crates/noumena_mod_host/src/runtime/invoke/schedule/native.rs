//! Native rules reach the host through [`NativeHost`], which applies what guest imports apply:
//! the shared request checks, the per-invocation call count (the output counting as one call),
//! and a latch, so the first host fault refuses every later call and fails the invocation even
//! if the rule ignores it. Commands arrive typed, so there is no frame to decode; the
//! transaction enforces their count, as for guests.
//!
//! Not yet matched (a v0.3 Task 6 gate): the guest's transfer byte budget, 4 MiB per call and
//! 16 MiB per invocation, including the 4 MiB command-frame bound.
use crate::runtime::{HostSlot, InvocationHost, InvocationMeta, invoke::classify::Diagnostic};
use noumena_mod_sdk::{
    Batch, Context, Coord, FaultCode, Host, HostError, HostResult, MigrationHost, PathOutcome,
    PathRequest, PlanHost, Query, Receipt, SpatialQuery, WorldInfo,
    abi::{Command, MAX_HOST_CALLS},
    guest::{Event, EventQuery, checks},
    schema::{Definition, DefinitionKey},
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
    fn read<T>(
        &self,
        check: impl FnOnce() -> HostResult<()>,
        call: impl FnOnce(&H) -> HostResult<T>,
    ) -> HostResult<T> {
        self.admit()?;
        check().map_err(|err| self.latch(err))?;
        self.in_host.set(true);
        self.settle(call(&*self.host), true)
    }

    fn write<T>(&mut self, call: impl FnOnce(&mut H) -> HostResult<T>) -> HostResult<T> {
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
pub(super) fn call<H: InvocationHost, T>(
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

impl<H: InvocationHost> PlanHost for NativeHost<'_, H> {
    fn context(&self) -> HostResult<Context> {
        self.read(|| Ok(()), |h| h.context())
    }

    fn world(&self) -> HostResult<WorldInfo> {
        self.read(|| Ok(()), |h| h.world())
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        self.read(
            || checks::definition_count(keys.len()),
            |h| h.definitions(keys),
        )
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        self.read(|| query.validate(), |h| h.query(query))
    }
}

impl<H: InvocationHost> Host for NativeHost<'_, H> {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>> {
        self.read(|| checks::event_query(&query), |h| h.events(query))
    }

    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        self.read(
            || checks::terrain_count(positions.len()),
            |h| h.terrain(positions),
        )
    }

    fn spatial(&self, queries: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        self.read(
            || checks::spatial(queries),
            |h| {
                let batches = h.spatial(queries)?;
                checks::spatial_results(&batches)?;
                Ok(batches)
            },
        )
    }

    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        self.read(|| checks::paths(requests), |h| h.paths(requests))
    }

    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        self.read(|| Ok(()), |h| h.random(stream, counter))
    }

    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        self.write(|h| h.submit(commands))
    }
}

impl<H: InvocationHost> MigrationHost for NativeHost<'_, H> {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()> {
        self.write(|h| InvocationHost::submit_migration(h, commands))
    }
}
