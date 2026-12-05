//! The engine's host for mod rules. For one leased planning pass or phase, [`EngineAdapter`]
//! owns the engine containers rules reach, moved out of the Bevy world without copying, and
//! stages each invocation in one transaction that commits only through the scheduler.
//!
//! This slice serves context, world metadata, definitions, random numbers, generic mod
//! components and events, the ecology's plant and animal records, and terrain inside each
//! system's footprint, read and written; spatial searches over those records, and paths over
//! that terrain, their work charged.
mod lease;
mod native;
mod paths;
mod terrain;
mod work;
pub(crate) use lease::Lease;
pub(crate) use native::{declare, register};
pub use paths::{PathCache, PathCaps};
pub(crate) use terrain::Footprints;
pub(crate) use work::Grant;
pub use work::SpatialCaps;

use crate::ecology::EcologyState;
use bevy_ecs::prelude::Resource;
use noumena_mod_host::{
    package::PackageSet,
    runtime::{InvocationHost, InvocationMeta, deterministic_random},
    storage::{ComponentStore, EventLog, Transaction, ValidatedTransaction},
};
use noumena_mod_sdk::{
    Batch, Context, Coord, FaultCode, Host, HostError, HostResult, PathOutcome, PathRequest,
    PlanHost, Query, Receipt, SpatialQuery, WorldInfo,
    abi::Command,
    guest::{Event, EventQuery},
    schema::{Definition, DefinitionKey},
};
use noumena_world::{ChunkStore, MaterialRegistry, WorldGen};
use std::{
    cell::RefCell,
    sync::{Arc, atomic::AtomicU64},
};
use work::Ledger;

/// The mod-owned part of the world: generic components and the event log.
#[derive(Resource, Debug)]
pub struct ModStorage {
    pub components: ComponentStore,
    pub events: EventLog,
}

/// Engine containers leased to one pass, and the invocation staged over them.
pub struct EngineAdapter {
    packages: Arc<PackageSet>,
    storage: ModStorage,
    materials: MaterialRegistry,
    ecology: Option<EcologyState>,
    /// The terrain, borrowed mutably within a read through the host's shared borrow, as the
    /// store generates and decompresses on demand; and how it generates. One borrow at a time,
    /// on one thread, so a `RefCell` serves.
    terrain: Option<RefCell<ChunkStore>>,
    generator: WorldGen,
    /// What the committed plan grants this tick's systems: their footprints as a planned tick
    /// runs, none as packages initialize or plans are made, where no chunk was prepared and so
    /// terrain is unavailable; and the caps on spatial work, and the session's so far.
    grant: Arc<Grant>,
    /// The open invocation's spatial work so far.
    spatial: AtomicU64,
    /// The maps the open invocation's paths admitted.
    maps: RefCell<paths::Maps>,
    /// The committed maps and searches every system's paths share, across ticks.
    cache: RefCell<PathCache>,
    seed: u64,
    tick: u64,
    world: WorldInfo,
    capacities: (u16, u16),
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

impl PlanHost for EngineAdapter {
    fn context(&self) -> HostResult<Context> {
        let (seed, tick) = (self.seed, self.tick);
        Ok(Context { seed, tick })
    }

    fn world(&self) -> HostResult<WorldInfo> {
        Ok(self.world)
    }

    fn world_metadata(&self) -> HostResult<noumena_mod_sdk::WorldMetadata> {
        Ok(self.metadata())
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        let packed = |name: &str| self.materials.index_of(name).map(|index| index.0);
        self.packages.registry().definitions(keys, packed)
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        let (store, registry) = (&self.storage.components, self.packages.registry());
        if store.is_native(query.component) {
            let (ecology, staged) = (self.ecology.as_ref(), self.staged.as_ref());
            return native::reads::query(ecology, staged, registry, query);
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

    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        self.read_terrain(positions)
    }

    fn spatial(&self, queries: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        noumena_mod_sdk::guest::checks::spatial(queries)?;
        let txn = self.open()?;
        let (ecology, registry) = (self.ecology.as_ref(), self.packages.registry());
        let mut ledger = Ledger::new(self.grant.caps, &self.spatial, &self.grant.session);
        let search = |query| native::spatial::spatial(ecology, txn, registry, query, &mut ledger);
        queries.iter().map(search).collect()
    }

    fn neighbors(
        &self,
        requests: &[noumena_mod_sdk::NeighborRequest],
    ) -> HostResult<Vec<noumena_mod_sdk::EdgeMask>> {
        self.find_neighbors(requests)
    }

    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        self.find_paths(requests)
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
        let invocation = self.invocation.as_ref();
        let footprints = (self.grant.footprints.as_ref()).filter(|_| self.terrain.is_some());
        let footprint = invocation
            .zip(footprints)
            .and_then(|((_, system), all)| all.get(system));
        let (materials, terrain) = (&self.materials, footprints.is_some());
        let txn = self.staged.as_mut().ok_or_else(missing)?;
        let (storage, registry) = (&self.storage, self.packages.registry());
        let (components, events) = (&storage.components, &storage.events);
        let habitat = self.world.habitat.is_some();
        let admit = |command: &Command<'_>| match *command {
            Command::Terrain { position, tile } if terrain => {
                terrain::admit(footprint, materials, position, tile)
            }
            Command::Terrain { .. } => Self::unavailable("terrain writes"),
            Command::Spawn { component, .. }
            | Command::Put { component, .. }
            | Command::Remove { component, .. }
                if !habitat && components.is_native(component) =>
            {
                let message = "no habitat holds plant or animal records";
                Err(HostError::new(FaultCode::Unavailable, message))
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
        self.spatial = AtomicU64::new(0);
        self.maps = RefCell::new(paths::Maps::new(self.grant.paths.working_set));
    }

    fn validate(&mut self) -> HostResult<()> {
        let missing = || HostError::new(FaultCode::Protocol, "no open invocation");
        let txn = self.staged.take().ok_or_else(missing)?;
        let storage = &self.storage;
        let registry = self.packages.registry();
        let validated = txn.validate(&storage.components, &storage.events, registry)?;
        if let Some(ecology) = &self.ecology {
            let (habitat, tick) = (self.world.habitat, self.tick);
            native::writes::check(ecology, registry, &validated, habitat, tick)?;
        }
        self.validated = Some(validated);
        Ok(())
    }

    fn commit(&mut self) {
        let validated = self.validated.take().expect("validated before commit");
        if let Some(store) = &mut self.terrain {
            let store = store.get_mut();
            terrain::apply(store, &self.generator, validated.terrain_edits());
        }
        let storage = &mut self.storage;
        let changes = storage.components.commit(validated, &mut storage.events);
        if let Some(ecology) = &mut self.ecology {
            native::writes::apply(ecology, self.packages.registry(), changes);
        }
        self.invocation = None;
    }

    fn abort(&mut self) {
        (self.staged, self.validated, self.invocation) = (None, None, None);
    }
}
