//! Generic component storage, bounded session events, and invocation-wide transactions.

mod events;
mod external;
mod restore;
mod table;
mod transaction;

pub use events::EventLog;
pub use external::NativeChange;
pub use transaction::{Staged, Transaction, ValidatedTransaction};

use crate::package::Registry;
use noumena_mod_sdk::{Batch, ComponentId, EntityId, FaultCode, HostError, HostResult, Query};
use std::collections::{BTreeMap, BTreeSet};
use table::ComponentTable;
use xxhash_rust::xxh3::Xxh3;

pub const RECORD_OVERHEAD_BYTES: usize = 128;
pub const EVENT_OVERHEAD_BYTES: usize = 24;

#[derive(Clone, Debug, Default)]
pub struct ComponentStore {
    page: transaction::PageCache,
    last_id: u64,
    tables: BTreeMap<ComponentId, ComponentTable>,
    entity_components: BTreeMap<EntityId, BTreeSet<ComponentId>>,
    external_records: BTreeMap<EntityId, external::External>,
    /// Components whose records the engine holds, with their owning packages.
    native: BTreeMap<ComponentId, String>,
    /// External records whose entity holds no generic component, so that counting live
    /// entities never walks the native records.
    external_only: usize,
    package_bytes: BTreeMap<String, usize>,
    session_bytes: usize,
}

impl ComponentStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_last_id(last_id: u64) -> Self {
        Self {
            last_id,
            ..Self::default()
        }
    }

    pub fn last_entity_id(&self) -> u64 {
        self.last_id
    }

    pub fn advance_last_id(&mut self, last_id: u64) -> HostResult<()> {
        if last_id < self.last_id {
            return Err(HostError::new(
                FaultCode::InvalidTransition,
                "cannot move monotonic entity allocator backwards",
            ));
        }
        self.last_id = last_id;
        Ok(())
    }

    pub fn package_bytes(&self, package: &str) -> usize {
        self.package_bytes.get(package).copied().unwrap_or(0)
    }

    pub fn session_bytes(&self) -> usize {
        self.session_bytes
    }

    pub fn get(&self, component: ComponentId, entity: EntityId) -> Option<&[u8]> {
        self.tables
            .get(&component)?
            .records
            .get(&entity)
            .map(|r| r.payload.as_slice())
    }

    pub fn components(&self) -> impl Iterator<Item = ComponentId> + '_ {
        self.tables.keys().copied()
    }

    pub fn records(&self, component: ComponentId) -> impl Iterator<Item = (EntityId, &[u8])> + '_ {
        self.tables
            .get(&component)
            .into_iter()
            .flat_map(|t| t.records.iter().map(|(&id, r)| (id, r.payload.as_slice())))
    }

    pub fn query(&self, registry: &Registry, query: Query) -> HostResult<Batch> {
        Transaction::new(0).query(self, registry, query)
    }

    /// Canonical XXH3-128 digest over allocator watermark and ordered component records.
    pub fn fingerprint(&self) -> u128 {
        let mut hash = Xxh3::new();
        hash.update(b"noumena:storage:1\0");
        hash.update(&self.last_id.to_le_bytes());
        for (&cid, table) in &self.tables {
            for (&eid, rec) in &table.records {
                hash.update(&cid.0.to_le_bytes());
                hash.update(&eid.get().to_le_bytes());
                hash.update(&(rec.payload.len() as u64).to_le_bytes());
                hash.update(&rec.payload);
            }
        }
        hash.digest128()
    }

    /// Infallibly apply a pre-validated transaction and its staged events. Records of native
    /// components are accounted, not stored, and returned for the engine to apply.
    pub fn commit(
        &mut self,
        validated: ValidatedTransaction,
        events: &mut EventLog,
    ) -> Vec<NativeChange> {
        let tx = validated.inner;
        if let Some(next_id) = tx.next_last_id {
            self.last_id = next_id;
        }
        for (pkg, delta) in tx.package_deltas {
            let next = (self.package_bytes(&pkg) as isize + delta) as usize;
            if next == 0 {
                self.package_bytes.remove(&pkg);
            } else {
                self.package_bytes.insert(pkg, next);
            }
        }
        self.session_bytes = (self.session_bytes as isize + tx.session_delta) as usize;
        let mut native = Vec::new();
        for (cid, changes) in tx.records {
            if self.is_native(cid) {
                native.push((cid, changes));
                continue;
            }
            for (eid, opt) in changes {
                self.page
                    .change(cid, eid, opt.as_ref().map(|r| r.payload.as_slice()));
                let table = self.tables.entry(cid).or_default();
                match opt {
                    Some(rec) => {
                        table.insert(eid, rec);
                        self.link(eid, cid);
                    }
                    None => {
                        table.remove(eid);
                        self.unlink(eid, cid);
                    }
                }
            }
            if self.tables.get(&cid).is_some_and(|table| table.is_empty()) {
                self.tables.remove(&cid);
            }
        }
        if !tx.events.is_empty() {
            events.commit_current(tx.events);
        }
        self.commit_native(native)
    }

    fn table(&self, component: ComponentId) -> Option<&ComponentTable> {
        self.tables.get(&component)
    }

    fn entity_set(&self, entity: EntityId) -> Option<&BTreeSet<ComponentId>> {
        self.entity_components.get(&entity)
    }
}
