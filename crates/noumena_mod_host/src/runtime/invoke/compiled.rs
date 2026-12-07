use super::InvocationMeta;
use crate::runtime::{
    CompiledMod, Diagnostic, HostSlot, INVOCATION_FUEL, InvocationHost, MAX_COMPONENT_HANDLES,
    PreparedMod, SandboxLimiter,
    bindings::{ClientInvocationData, InvocationData, PhaseKind, server::build_server_linker},
};
use noumena_mod_sdk::{
    Batch, Chunk, Context, Coord, Host, HostResult, PathOutcome, PathRequest, PlanHost, Query,
    Receipt, SpatialQuery, WorldInfo,
    abi::{Command, MAX_CALL_BYTES},
    guest::{Event, EventQuery},
    schema::{Definition, DefinitionKey},
};
use wasmtime::{Engine, Store};

#[derive(Clone, Copy, Debug)]
pub struct StoreOptions {
    pub fuel: u64,
    /// Epoch ticks after setup before the watchdog traps. The default of 2 guarantees at least
    /// one full tick period, however close to a tick boundary an invocation starts.
    pub epoch_deadline: u64,
    /// Test-only fault injection: fail to set up the store of every server invocation in this
    /// phase, as the host running out of memory would; client invocations ignore it. It can only make an invocation fail, never
    /// relax a limit, so leaving it reachable cannot weaken the sandbox.
    #[doc(hidden)]
    pub fail_setup: Option<PhaseKind>,
}

impl Default for StoreOptions {
    fn default() -> Self {
        Self {
            fuel: INVOCATION_FUEL,
            epoch_deadline: 2,
            fail_setup: None,
        }
    }
}

/// Store data that carries its invocation's sandbox limiter.
pub(crate) trait Limited: 'static {
    fn sandbox(&mut self) -> &mut SandboxLimiter;
}

impl<H: 'static> Limited for InvocationData<H> {
    fn sandbox(&mut self) -> &mut SandboxLimiter {
        &mut self.limiter
    }
}

impl Limited for ClientInvocationData {
    fn sandbox(&mut self) -> &mut SandboxLimiter {
        &mut self.limiter
    }
}

/// A fresh store with every invocation limit applied. Hostcall fuel bounds the guest bytes
/// lifted by any one host call to the call transfer cap. Setup fails only for the engine's own
/// reasons, such as its allocation failing; the caller classifies the error as it would a
/// failed instantiation's.
pub(crate) fn new_store<T: Limited>(
    engine: &Engine,
    data: T,
    options: StoreOptions,
) -> wasmtime::Result<Store<T>> {
    let mut store = Store::try_new(engine, data)?;
    store.limiter(|data| data.sandbox());
    store.set_fuel(options.fuel)?;
    store.epoch_deadline_trap();
    store.set_epoch_deadline(options.epoch_deadline);
    store.set_hostcall_fuel(MAX_CALL_BYTES);
    store.set_max_component_handles(MAX_COMPONENT_HANDLES);
    Ok(store)
}

impl CompiledMod {
    fn prepared<H: InvocationHost + 'static>(
        &self,
        meta: InvocationMeta<'_>,
    ) -> Result<PreparedMod<H>, Diagnostic> {
        let linker = build_server_linker::<H>(&self.engine.inner)
            .map_err(|e| Diagnostic::from_host_error(meta.package, meta.system, meta.tick, e))?;
        self.prepare(&linker)
            .map_err(|e| Diagnostic::from_host_error(meta.package, meta.system, meta.tick, e))
    }

    pub fn invoke_initialize<H: InvocationHost + 'static>(
        &self,
        slot: &mut HostSlot<H>,
        package: &str,
        tick: u64,
    ) -> Result<Vec<u8>, Diagnostic> {
        self.prepared(InvocationMeta {
            package,
            system: "initialize",
            tick,
        })?
        .invoke_initialize(slot, package, tick)
    }

    pub fn invoke_plan<H: InvocationHost + 'static>(
        &self,
        slot: &mut HostSlot<H>,
        package: &str,
        system: &str,
        tick: u64,
        state: &[u8],
    ) -> Result<Vec<Chunk>, Diagnostic> {
        self.prepared(InvocationMeta {
            package,
            system,
            tick,
        })?
        .invoke_plan(slot, package, system, tick, state)
    }

    pub fn invoke_run<H: InvocationHost + 'static>(
        &self,
        slot: &mut HostSlot<H>,
        meta: InvocationMeta<'_>,
        state: &[u8],
    ) -> Result<Vec<u8>, Diagnostic> {
        self.prepared(meta)?.invoke_run(slot, meta, state)
    }

    pub fn invoke_migrate<H: InvocationHost + 'static>(
        &self,
        slot: &mut HostSlot<H>,
        package: &str,
        tick: u64,
        from_version: u32,
        to_version: u32,
        state: &[u8],
    ) -> Result<Vec<u8>, Diagnostic> {
        self.prepared(InvocationMeta {
            package,
            system: "migrate-state",
            tick,
        })?
        .invoke_migrate(slot, package, tick, from_version, to_version, state)
    }
}

pub(crate) struct CompileCheckHost;

impl PlanHost for CompileCheckHost {
    fn context(&self) -> HostResult<Context> {
        unreachable!()
    }
    fn world(&self) -> HostResult<WorldInfo> {
        unreachable!()
    }
    fn definitions(&self, _: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        unreachable!()
    }
    fn query(&self, _: Query) -> HostResult<Batch> {
        unreachable!()
    }
}

impl Host for CompileCheckHost {
    fn events(&self, _: EventQuery) -> HostResult<Vec<Event>> {
        unreachable!()
    }
    fn terrain(&self, _: &[Coord]) -> HostResult<Vec<u32>> {
        unreachable!()
    }
    fn spatial(&self, _: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        unreachable!()
    }
    fn paths(&self, _: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        unreachable!()
    }
    fn random(&self, _: u64, _: u64) -> HostResult<u64> {
        unreachable!()
    }
    fn submit(&mut self, _: &[Command<'_>]) -> HostResult<Receipt> {
        unreachable!()
    }
}

impl InvocationHost for CompileCheckHost {
    fn submit_migration(&mut self, _: &[Command<'_>]) -> HostResult<()> {
        unreachable!()
    }
    fn begin(&mut self, _: InvocationMeta<'_>) {}
    fn validate(&mut self) -> HostResult<()> {
        unreachable!()
    }
    fn commit(&mut self) {}
    fn abort(&mut self) {}
}
