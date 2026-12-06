//! Records the engine holds natively. Their components are declared native; each such record
//! is accounted against the shared quotas as an external record of its component, owned by the
//! component's package like any record, while its payload stays with the engine.
use super::{
    ComponentStore,
    table::{StoredRecord, charge_for},
};
use crate::package::Registry;
use noumena_mod_sdk::{ComponentId, EntityId, FaultCode, HostError, HostResult};
use std::collections::BTreeMap;

/// A committed change to a record the engine holds: its new payload, or `None` once removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeChange {
    pub component: ComponentId,
    pub entity: EntityId,
    pub payload: Option<Vec<u8>>,
}

/// A record the engine holds: its component and payload length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct External {
    pub component: ComponentId,
    pub len: usize,
}

impl ComponentStore {
    /// Declares `components` native: their records commit to the engine, not to this store.
    pub fn set_native(
        &mut self,
        registry: &Registry,
        components: impl IntoIterator<Item = ComponentId>,
    ) -> HostResult<()> {
        let mut native = self.native.clone();
        for component in components {
            let unknown = || HostError::new(FaultCode::InvalidId, "unknown component");
            let (owner, _) = registry.component(component).ok_or_else(unknown)?;
            native.insert(component, owner.to_owned());
        }
        self.native = native;
        Ok(())
    }

    pub fn is_native(&self, component: ComponentId) -> bool {
        self.native.contains_key(&component)
    }

    /// Entities holding a generic component or an external record, counting each once.
    pub fn live_entity_count(&self) -> usize {
        self.entity_components.len() + self.external_only
    }

    pub fn is_live(&self, entity: EntityId) -> bool {
        self.entity_components.contains_key(&entity) || self.external_records.contains_key(&entity)
    }

    pub fn is_external(&self, entity: EntityId) -> bool {
        self.external_records.contains_key(&entity)
    }

    /// The native component `entity` holds a record of, if any.
    pub fn external_component(&self, entity: EntityId) -> Option<ComponentId> {
        self.external_records
            .get(&entity)
            .map(|record| record.component)
    }

    /// Whether `entity` holds a committed record of `component`, generic or native.
    pub(super) fn holds(&self, entity: EntityId, component: ComponentId) -> bool {
        self.external_component(entity) == Some(component)
            || (self.entity_components.get(&entity)).is_some_and(|set| set.contains(&component))
    }

    /// What `entity`'s committed record of `component` is charged, if it holds one.
    pub(super) fn committed_charge(
        &self,
        component: ComponentId,
        entity: EntityId,
    ) -> Option<usize> {
        if let Some(record) = self.table(component).and_then(|t| t.records.get(&entity)) {
            return Some(record.charge());
        }
        let external = self.external_records.get(&entity)?;
        (external.component == component).then(|| charge_for(external.len))
    }

    /// Accounts a record of the native `component` the engine holds for `entity`, replacing any
    /// earlier accounting for it, and never refuses it: the engine's store is authoritative, so
    /// the quotas it fills bound only the writes mods make.
    ///
    /// # Panics
    /// If `component` is not native: an engine accounts only records it holds.
    pub fn account_external(&mut self, entity: EntityId, component: ComponentId, len: usize) {
        self.remove_external(entity);
        let owner = self
            .native
            .get(&component)
            .expect("a native component")
            .clone();
        let charge = charge_for(len);
        *self.package_bytes.entry(owner).or_default() += charge;
        self.session_bytes += charge;
        self.last_id = self.last_id.max(entity.get());
        self.keep_external(entity, External { component, len });
    }

    /// Ends the accounting for `entity`'s external record, refunding its charge.
    pub fn remove_external(&mut self, entity: EntityId) {
        if let Some(External { component, len }) = self.drop_external(entity) {
            let charge = charge_for(len);
            let owner = &self.native[&component];
            if let Some(used) = self.package_bytes.get_mut(owner) {
                *used = used.saturating_sub(charge);
                if *used == 0 {
                    self.package_bytes.remove(owner);
                }
            }
            self.session_bytes = self.session_bytes.saturating_sub(charge);
        }
    }

    /// Forgets a record the engine removed on its own, and with it every generic component of
    /// its entity, refunding each: the entity is gone.
    pub fn forget_native(&mut self, registry: &Registry, entity: EntityId) {
        self.remove_external(entity);
        let components = self.entity_components.remove(&entity).unwrap_or_default();
        for component in components {
            let table = self
                .tables
                .get_mut(&component)
                .expect("a linked component's table");
            self.page.change(component, entity, None);
            let record = table.remove(entity).expect("a linked component's record");
            if table.is_empty() {
                self.tables.remove(&component);
            }
            let (owner, _) = registry.component(component).expect("a stored component");
            let used = self
                .package_bytes
                .get_mut(owner)
                .expect("charged to its owner");
            *used -= record.charge();
            if *used == 0 {
                self.package_bytes.remove(owner);
            }
            self.session_bytes -= record.charge();
        }
    }

    /// Accounts a transaction's staged native records without charging them again, as its
    /// deltas already did, and returns the changes the engine must apply: every removal first,
    /// so an entity may give up one native record for another in one transaction.
    pub(super) fn commit_native(
        &mut self,
        staged: Vec<(ComponentId, BTreeMap<EntityId, Option<StoredRecord>>)>,
    ) -> Vec<NativeChange> {
        let mut changes = Vec::new();
        for (component, records) in &staged {
            for (&entity, _) in records.iter().filter(|(_, record)| record.is_none()) {
                if self.external_component(entity) == Some(*component) {
                    self.drop_external(entity);
                    let (component, payload) = (*component, None);
                    changes.push(NativeChange {
                        component,
                        entity,
                        payload,
                    });
                }
            }
        }
        for (component, records) in staged {
            for (entity, record) in records {
                let Some(record) = record else { continue };
                let len = record.payload.len();
                self.keep_external(entity, External { component, len });
                let payload = Some(record.payload);
                changes.push(NativeChange {
                    component,
                    entity,
                    payload,
                });
            }
        }
        changes
    }

    /// Gives `entity` the generic `component`; an external record's entity, once it holds one,
    /// is counted by its components.
    pub(super) fn link(&mut self, entity: EntityId, component: ComponentId) {
        let components = self.entity_components.entry(entity).or_default();
        if components.is_empty() && self.external_records.contains_key(&entity) {
            self.external_only -= 1;
        }
        components.insert(component);
    }

    /// Takes the generic `component` from `entity`; its last one leaves only its external
    /// record, if it has one, to count it.
    pub(super) fn unlink(&mut self, entity: EntityId, component: ComponentId) {
        let Some(components) = self.entity_components.get_mut(&entity) else {
            return;
        };
        components.remove(&component);
        if components.is_empty() {
            self.entity_components.remove(&entity);
            self.external_only += usize::from(self.external_records.contains_key(&entity));
        }
    }

    /// Records `entity`'s external record without changing any quota.
    pub(super) fn keep_external(&mut self, entity: EntityId, record: External) {
        let unseen = self.external_records.insert(entity, record).is_none();
        let bare = !self.entity_components.contains_key(&entity);
        self.external_only += usize::from(unseen && bare);
    }

    /// Forgets `entity`'s external record without changing any quota, returning it.
    pub(super) fn drop_external(&mut self, entity: EntityId) -> Option<External> {
        let record = self.external_records.remove(&entity)?;
        let bare = !self.entity_components.contains_key(&entity);
        self.external_only -= usize::from(bare);
        Some(record)
    }
}
