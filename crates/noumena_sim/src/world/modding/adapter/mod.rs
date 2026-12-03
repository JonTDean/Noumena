//! The engine's host for mod rules. For one leased planning pass or phase, [`EngineAdapter`]
//! owns the engine containers rules reach, moved out of the Bevy world without copying, and
//! stages each invocation in one transaction that commits only through the scheduler.
//!
//! This slice serves context, world metadata, definitions, random numbers, generic mod
//! components and events, and reads of the ecology's plant and animal records. Writes to those
//! records, terrain reads and writes, spatial and path services answer `Unavailable` until
//! their engine services land, so nothing is accepted and then lost.
mod lease;
mod native;
mod records;
pub(crate) use lease::Lease;
pub(crate) use native::{declare, register};

use crate::ecology::EcologyState;
use bevy_ecs::prelude::Resource;
use noumena_mod_host::{
    package::{PackageSet, Registry},
    runtime::{InvocationHost, InvocationMeta, deterministic_random},
    storage::{ComponentStore, EventLog, Transaction, ValidatedTransaction},
};
use noumena_mod_sdk::{
    Batch, ComponentId, Context, Coord, FaultCode, Host, HostError, HostResult, PathOutcome,
    PathRequest, PlanHost, Query, Receipt, SpatialQuery, WorldInfo,
    abi::Command,
    guest::{Event, EventQuery},
    schema::{Definition, DefinitionKey, SchemaKind},
};
use noumena_world::MaterialRegistry;
use std::sync::Arc;

/// The mod-owned part of the world: generic components and the event log.
#[derive(Resource, Debug)]
pub struct ModStorage {
    pub components: ComponentStore,
    pub events: EventLog,
}

impl ModStorage {
    pub fn new(tick: u64) -> Self {
        Self {
            components: ComponentStore::new(),
            events: EventLog::new(tick),
        }
    }
}

/// Engine containers leased to one pass, and the invocation staged over them.
pub struct EngineAdapter {
    packages: Arc<PackageSet>,
    storage: ModStorage,
    materials: MaterialRegistry,
    ecology: Option<EcologyState>,
    seed: u64,
    tick: u64,
    world: WorldInfo,
    /// The open invocation's package and system, for its random streams.
    invocation: Option<(String, String)>,
    staged: Option<Transaction>,
    validated: Option<ValidatedTransaction>,
}

impl EngineAdapter {
    fn unavailable<T>(service: &str) -> HostResult<T> {
        let message = format!("{service} is not available in this engine yet");
        Err(HostError::new(FaultCode::Unavailable, message))
    }

    fn open(&self) -> HostResult<&Transaction> {
        let missing = || HostError::new(FaultCode::Protocol, "no open invocation");
        self.staged.as_ref().ok_or_else(missing)
    }
}

/// Whether the engine holds `component`'s records natively: plant and animal records.
fn native(registry: &Registry, component: ComponentId) -> bool {
    let kind = registry.component(component).map(|(_, schema)| schema.kind);
    matches!(kind, Some(SchemaKind::Plant | SchemaKind::Animal))
}

impl PlanHost for EngineAdapter {
    fn context(&self) -> HostResult<Context> {
        let (seed, tick) = (self.seed, self.tick);
        Ok(Context { seed, tick })
    }

    fn world(&self) -> HostResult<WorldInfo> {
        Ok(self.world)
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        let packed = |name: &str| self.materials.index_of(name).map(|index| index.0);
        self.packages.registry().definitions(keys, packed)
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        let (store, registry) = (&self.storage.components, self.packages.registry());
        if native(registry, query.component) {
            return records::query(self.ecology.as_ref(), registry, query);
        }
        match &self.staged {
            Some(txn) => txn.query(store, registry, query),
            None => store.query(registry, query),
        }
    }
}

impl Host for EngineAdapter {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>> {
        let registry = self.packages.registry();
        self.open()?.events(&self.storage.events, registry, query)
    }

    fn terrain(&self, _: &[Coord]) -> HostResult<Vec<u32>> {
        Self::unavailable("terrain")
    }

    fn spatial(&self, _: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        Self::unavailable("spatial search")
    }

    fn paths(&self, _: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        Self::unavailable("path search")
    }

    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        let (package, system) = (self.invocation.as_ref())
            .ok_or_else(|| HostError::new(FaultCode::Protocol, "no open invocation"))?;
        let (seed, tick) = (self.seed, self.tick);
        Ok(deterministic_random(
            seed, package, system, tick, stream, counter,
        ))
    }

    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        let missing = || HostError::new(FaultCode::Protocol, "no open invocation");
        let txn = self.staged.as_mut().ok_or_else(missing)?;
        let (storage, registry) = (&self.storage, self.packages.registry());
        let (components, events) = (&storage.components, &storage.events);
        let admit = |command: &Command<'_>| match *command {
            Command::Terrain { .. } => Self::unavailable("terrain writes"),
            Command::Put { entity, .. }
            | Command::Remove { entity, .. }
            | Command::Despawn { entity }
                if components.is_external(entity) =>
            {
                Self::unavailable("native record access")
            }
            Command::Spawn { component, .. }
            | Command::Put { component, .. }
            | Command::Remove { component, .. }
                if native(registry, component) =>
            {
                Self::unavailable("native record access")
            }
            _ => Ok(()),
        };
        txn.submit_with(components, events, registry, commands, admit)
    }
}

impl InvocationHost for EngineAdapter {
    fn submit_migration(&mut self, _: &[Command<'_>]) -> HostResult<()> {
        Self::unavailable("state migration")
    }

    fn begin(&mut self, meta: InvocationMeta<'_>) {
        self.invocation = Some((meta.package.to_owned(), meta.system.to_owned()));
        self.staged = Some(Transaction::new(meta.tick));
        self.validated = None;
    }

    fn validate(&mut self) -> HostResult<()> {
        let missing = || HostError::new(FaultCode::Protocol, "no open invocation");
        let txn = self.staged.take().ok_or_else(missing)?;
        let storage = &self.storage;
        let registry = self.packages.registry();
        self.validated = Some(txn.validate(&storage.components, &storage.events, registry)?);
        Ok(())
    }

    fn commit(&mut self) {
        let validated = self.validated.take().expect("validated before commit");
        let storage = &mut self.storage;
        let native = storage.components.commit(validated, &mut storage.events);
        assert!(
            native.is_empty(),
            "native-kind writes are refused before validation"
        );
        self.invocation = None;
    }

    fn abort(&mut self) {
        (self.staged, self.validated, self.invocation) = (None, None, None);
    }
}
