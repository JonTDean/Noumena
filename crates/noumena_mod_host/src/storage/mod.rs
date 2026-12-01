//! Generic component storage, bounded session events, and invocation-wide transactions.

mod events;
mod table;
mod transaction;

pub use events::EventLog;
pub use transaction::{Transaction, ValidatedTransaction};

use crate::package::Registry;
use noumena_mod_sdk::{
    Batch, ComponentId, EntityId, FaultCode, HostError, HostResult, Query,
    abi::{MAX_ENTITIES, MAX_PACKAGE_COMPONENT_BYTES, MAX_SESSION_COMPONENT_BYTES},
};
use std::collections::{BTreeMap, BTreeSet};
use table::{ComponentTable, charge_for};
use xxhash_rust::xxh3::Xxh3;

pub const RECORD_OVERHEAD_BYTES: usize = 128;
pub const EVENT_OVERHEAD_BYTES: usize = 24;

#[derive(Clone, Debug, Default)]
pub struct ComponentStore {
    last_id: u64,
    tables: BTreeMap<ComponentId, ComponentTable>,
    entity_components: BTreeMap<EntityId, BTreeSet<ComponentId>>,
    external_entities: BTreeSet<EntityId>,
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

    pub fn live_entity_count(&self) -> usize {
        let extra = self
            .external_entities
            .iter()
            .filter(|id| !self.entity_components.contains_key(id))
            .count();
        self.entity_components.len() + extra
    }

    pub fn is_live(&self, entity: EntityId) -> bool {
        self.entity_components.contains_key(&entity) || self.external_entities.contains(&entity)
    }

    pub fn is_external(&self, entity: EntityId) -> bool {
        self.external_entities.contains(&entity)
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

    /// Account a native-backed record (e.g. authoritative plant/animal) against shared quotas.
    pub fn insert_external(
        &mut self,
        package: &str,
        entity: EntityId,
        payload_len: usize,
    ) -> HostResult<()> {
        let charge = charge_for(payload_len);
        let new_live = if self.is_live(entity) {
            self.live_entity_count()
        } else {
            self.live_entity_count() + 1
        };
        if new_live > MAX_ENTITIES {
            return Err(HostError::new(FaultCode::Limit, "session entity limit"));
        }
        let pkg = self.package_bytes(package) + charge;
        let sess = self.session_bytes + charge;
        if pkg > MAX_PACKAGE_COMPONENT_BYTES || sess > MAX_SESSION_COMPONENT_BYTES {
            return Err(HostError::new(FaultCode::Limit, "component storage bytes"));
        }
        if entity.get() > self.last_id {
            self.last_id = entity.get();
        }
        self.external_entities.insert(entity);
        *self.package_bytes.entry(package.to_owned()).or_default() = pkg;
        self.session_bytes = sess;
        Ok(())
    }

    pub fn remove_external(&mut self, package: &str, entity: EntityId, payload_len: usize) {
        if self.external_entities.remove(&entity) {
            let charge = charge_for(payload_len);
            if let Some(used) = self.package_bytes.get_mut(package) {
                *used = used.saturating_sub(charge);
                if *used == 0 {
                    self.package_bytes.remove(package);
                }
            }
            self.session_bytes = self.session_bytes.saturating_sub(charge);
        }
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

    /// Infallibly apply a pre-validated transaction and its staged events.
    pub fn commit(&mut self, validated: ValidatedTransaction, events: &mut EventLog) {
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
        for (cid, changes) in tx.records {
            let table = self.tables.entry(cid).or_default();
            for (eid, opt) in changes {
                match opt {
                    Some(rec) => {
                        table.insert(eid, rec);
                        self.entity_components.entry(eid).or_default().insert(cid);
                    }
                    None => {
                        table.remove(eid);
                        if let Some(set) = self.entity_components.get_mut(&eid) {
                            set.remove(&cid);
                            if set.is_empty() {
                                self.entity_components.remove(&eid);
                            }
                        }
                    }
                }
            }
            if table.is_empty() {
                self.tables.remove(&cid);
            }
        }
        if !tx.events.is_empty() {
            events.commit_current(tx.events);
        }
    }

    fn table(&self, component: ComponentId) -> Option<&ComponentTable> {
        self.tables.get(&component)
    }

    fn entity_set(&self, entity: EntityId) -> Option<&BTreeSet<ComponentId>> {
        self.entity_components.get(&entity)
    }
}
