//! A host over the real component store, event log and transaction, so scheduler tests observe
//! exactly what an invocation stages, commits or discards.
use noumena_mod_host::{
    package::PackageSet,
    runtime::{InvocationHost, InvocationMeta, deterministic_random},
    storage::{ComponentStore, EventLog, Transaction, ValidatedTransaction},
};
use noumena_mod_sdk::{
    Batch, Bounds, Context, Coord, FaultCode, Host, HostError, HostResult, PathOutcome,
    PathRequest, PlanHost, Query, Receipt, SpatialQuery, WorldInfo,
    abi::Command,
    guest::{Event, EventQuery},
    schema::{Definition, DefinitionKey},
};

pub struct StoreHost {
    pub set: PackageSet,
    pub store: ComponentStore,
    pub events: EventLog,
    staged: Option<Transaction>,
    validated: Option<ValidatedTransaction>,
    pub commits: usize,
    pub aborts: usize,
    /// Refuse every transaction at validation.
    pub fail_validate: bool,
    /// Panic inside `validate`, as an engine invariant failure would.
    pub panic_on_validate: bool,
    /// Panic inside `terrain`, as an engine invariant failure would.
    pub panic_on_terrain: bool,
    /// Fail `context` as the host running out of memory would.
    pub out_of_memory: bool,
    /// Returned for every definition key; `None` when unset.
    pub definition: Option<Definition>,
}

impl StoreHost {
    pub fn new(set: PackageSet, tick: u64) -> Self {
        Self {
            set,
            store: ComponentStore::new(),
            events: EventLog::new(tick),
            staged: None,
            validated: None,
            commits: 0,
            aborts: 0,
            fail_validate: false,
            panic_on_validate: false,
            panic_on_terrain: false,
            out_of_memory: false,
            definition: None,
        }
    }

    fn unavailable<T>() -> HostResult<T> {
        Err(HostError::new(
            FaultCode::Unavailable,
            "not in this test host",
        ))
    }
}

impl PlanHost for StoreHost {
    fn context(&self) -> HostResult<Context> {
        if self.out_of_memory {
            return Err(HostError::new(FaultCode::Memory, "host out of memory"));
        }
        let tick = self.events.current_tick();
        Ok(Context { seed: 42, tick })
    }

    fn world(&self) -> HostResult<WorldInfo> {
        let extent = Bounds {
            min: Coord { x: 0, y: 0, z: 0 },
            max: Coord { x: 8, y: 8, z: 8 },
        };
        let (habitat, active) = (None, None);
        Ok(WorldInfo {
            extent,
            habitat,
            active,
        })
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        Ok(vec![self.definition.clone(); keys.len()])
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        let registry = self.set.registry();
        match &self.staged {
            Some(txn) => txn.query(&self.store, registry, query),
            None => self.store.query(registry, query),
        }
    }
}

impl Host for StoreHost {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>> {
        let registry = self.set.registry();
        match &self.staged {
            Some(txn) => txn.events(&self.events, registry, query),
            None => self.events.query(registry, query),
        }
    }

    fn terrain(&self, _: &[Coord]) -> HostResult<Vec<u32>> {
        assert!(!self.panic_on_terrain, "simulated host invariant failure");
        Self::unavailable()
    }

    fn spatial(&self, _: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        Self::unavailable()
    }

    fn paths(&self, _: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        Self::unavailable()
    }

    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        Ok(deterministic_random(42, "test", "test", 0, stream, counter))
    }

    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        let txn = (self.staged.as_mut())
            .ok_or_else(|| HostError::new(FaultCode::Protocol, "no open transaction"))?;
        txn.submit(&self.store, &self.events, self.set.registry(), commands)
    }
}

impl InvocationHost for StoreHost {
    fn submit_migration(&mut self, _: &[Command<'_>]) -> HostResult<()> {
        Err(HostError::new(
            FaultCode::ReadOnly,
            "no migration in this test host",
        ))
    }

    fn begin(&mut self, meta: InvocationMeta<'_>) {
        self.staged = Some(Transaction::new(meta.tick));
        self.validated = None;
    }

    fn validate(&mut self) -> HostResult<()> {
        let txn = (self.staged.take())
            .ok_or_else(|| HostError::new(FaultCode::Protocol, "no open transaction"))?;
        assert!(!self.panic_on_validate, "simulated validation failure");
        if self.fail_validate {
            return Err(HostError::new(
                FaultCode::InvalidTransition,
                "scripted refusal",
            ));
        }
        let validated = txn.validate(&self.store, &self.events, self.set.registry())?;
        self.validated = Some(validated);
        Ok(())
    }

    fn commit(&mut self) {
        let validated = self.validated.take().expect("validated before commit");
        self.store.commit(validated, &mut self.events);
        self.commits += 1;
    }

    fn abort(&mut self) {
        self.staged = None;
        self.validated = None;
        self.aborts += 1;
    }
}
