mod apply;
mod query;
pub(super) use query::page::PageCache;
mod stage;
mod undo;

use super::{ComponentStore, EventLog, table::StoredRecord};
use crate::package::Registry;
use apply::check_projected;
use noumena_mod_sdk::{
    ComponentId, Coord, EntityId, FaultCode, HostError, HostResult, abi::Command, guest::Receipt,
};
use std::collections::{BTreeMap, BTreeSet};
use undo::BatchUndo;

#[derive(Clone, Debug)]
pub(in crate::storage) enum TouchEntity {
    Despawned,
    Active {
        added: BTreeSet<ComponentId>,
        removed: BTreeSet<ComponentId>,
    },
}

/// Owned invocation-wide delta staging with no borrows into engine resources.
#[derive(Debug)]
pub struct Transaction {
    pub(super) tick: u64,
    pub(super) poison: Option<HostError>,
    pub(super) base_last_id: Option<u64>,
    pub(super) next_last_id: Option<u64>,
    pub(super) command_count: usize,
    pub(super) live_delta: isize,
    pub(super) session_delta: isize,
    pub(super) package_deltas: BTreeMap<String, isize>,
    pub(super) records: BTreeMap<ComponentId, BTreeMap<EntityId, Option<StoredRecord>>>,
    pub(super) entities: BTreeMap<EntityId, TouchEntity>,
    pub(super) events: Vec<(u32, Vec<u8>)>,
    pub(super) event_bytes_delta: usize,
    pub(super) terrain_edits: Vec<(Coord, u32)>,
    pub(super) terrain_overlay: BTreeMap<Coord, u32>,
}

/// Sealed token proving all staged mutations passed store, schema, and quota validation.
#[derive(Debug)]
pub struct ValidatedTransaction {
    pub(super) inner: Transaction,
}

impl ValidatedTransaction {
    pub fn terrain_edits(&self) -> &[(Coord, u32)] {
        &self.inner.terrain_edits
    }

    pub fn despawned_entities(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.inner
            .entities
            .iter()
            .filter_map(|(&id, state)| matches!(state, TouchEntity::Despawned).then_some(id))
    }

    /// The records of `component` it would write: see [`Transaction::staged`].
    pub fn staged(&self, component: ComponentId) -> impl Iterator<Item = Staged<'_>> {
        self.inner.staged(component)
    }
}

/// A staged record: its entity, and its payload, or `None` where the transaction leaves none.
pub type Staged<'a> = (EntityId, Option<&'a [u8]>);

impl Transaction {
    pub fn new(tick: u64) -> Self {
        Self {
            tick,
            poison: None,
            base_last_id: None,
            next_last_id: None,
            command_count: 0,
            live_delta: 0,
            session_delta: 0,
            package_deltas: BTreeMap::new(),
            records: BTreeMap::new(),
            entities: BTreeMap::new(),
            events: Vec::new(),
            event_bytes_delta: 0,
            terrain_edits: Vec::new(),
            terrain_overlay: BTreeMap::new(),
        }
    }

    /// Shared allocator as this invocation leaves it, even after staged spawns.
    pub fn last_entity_id(&self, store: &ComponentStore) -> u64 {
        self.next_last_id.unwrap_or_else(|| store.last_entity_id())
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// The records of `component` this transaction stages, in ID order.
    pub fn staged(&self, component: ComponentId) -> impl Iterator<Item = Staged<'_>> {
        let records = self.records.get(&component).into_iter().flatten();
        records.map(|(&entity, record)| (entity, record.as_ref().map(|r| &r.payload[..])))
    }

    /// Whether this transaction stages `entity`'s record of `component`, written or removed.
    pub fn stages(&self, component: ComponentId, entity: EntityId) -> bool {
        (self.records.get(&component)).is_some_and(|records| records.contains_key(&entity))
    }

    pub fn command_count(&self) -> usize {
        self.command_count
    }

    pub fn terrain_at(&self, position: Coord) -> Option<u32> {
        self.terrain_overlay.get(&position).copied()
    }

    pub fn terrain_edits(&self) -> &[(Coord, u32)] {
        &self.terrain_edits
    }

    pub fn latch_fault(&mut self, error: HostError) {
        if self.poison.is_none() {
            self.poison = Some(error);
        }
    }

    pub fn fault(&self) -> Option<&HostError> {
        self.poison.as_ref()
    }

    pub fn submit(
        &mut self,
        store: &ComponentStore,
        events: &EventLog,
        registry: &Registry,
        commands: &[Command<'_>],
    ) -> HostResult<Receipt> {
        self.submit_with(store, events, registry, commands, |_| Ok(()))
    }

    /// Submits `commands` with an engine check, `admit`, that runs on each command in order
    /// before the transaction's own checks: an engine refuses there what it cannot yet apply.
    pub fn submit_with(
        &mut self,
        store: &ComponentStore,
        events: &EventLog,
        registry: &Registry,
        commands: &[Command<'_>],
        mut admit: impl FnMut(&Command<'_>) -> HostResult<()>,
    ) -> HostResult<Receipt> {
        if let Some(err) = &self.poison {
            return Err(err.clone());
        }
        let mut undo = BatchUndo::capture(self);
        match self.apply_batch(
            store, events, registry, None, commands, &mut undo, &mut admit,
        ) {
            Ok(receipt) => Ok(receipt),
            Err(err) => {
                self.rollback(undo);
                self.latch_fault(err.clone());
                Err(err)
            }
        }
    }

    pub fn submit_migration(
        &mut self,
        store: &ComponentStore,
        events: &EventLog,
        registry: &Registry,
        owner_package: &str,
        commands: &[Command<'_>],
    ) -> HostResult<()> {
        if let Some(err) = &self.poison {
            return Err(err.clone());
        }
        let mut undo = BatchUndo::capture(self);
        match self.apply_batch(
            store,
            events,
            registry,
            Some(owner_package),
            commands,
            &mut undo,
            &mut |_| Ok(()),
        ) {
            Ok(_) => Ok(()),
            Err(err) => {
                self.rollback(undo);
                self.latch_fault(err.clone());
                Err(err)
            }
        }
    }

    pub fn validate(
        self,
        store: &ComponentStore,
        events: &EventLog,
        _registry: &Registry,
    ) -> HostResult<ValidatedTransaction> {
        if let Some(err) = self.poison {
            return Err(err);
        }
        if self
            .base_last_id
            .is_some_and(|b| b != store.last_entity_id())
        {
            return Err(HostError::new(
                FaultCode::InvalidTransition,
                "underlying store allocator changed during transaction",
            ));
        }
        if !self.events.is_empty() && events.current_tick() != self.tick {
            return Err(HostError::new(
                FaultCode::InvalidTransition,
                "underlying event log tick changed during transaction",
            ));
        }
        check_projected(store, events, &self)?;
        Ok(ValidatedTransaction { inner: self })
    }
}
