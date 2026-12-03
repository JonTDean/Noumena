use super::{TouchEntity, Transaction, undo::BatchUndo};
use crate::{
    package::Registry,
    storage::{ComponentStore, table::StoredRecord},
};
use noumena_mod_sdk::{ComponentId, EntityId, FaultCode, HostError, HostResult, abi::Command};
use std::collections::BTreeSet;

pub(super) fn check_migration_owner(
    registry: &Registry,
    owner: &str,
    cmd: Command<'_>,
) -> HostResult<()> {
    let cid = match cmd {
        Command::Put { component, .. } | Command::Remove { component, .. } => component,
        _ => {
            return Err(HostError::new(
                FaultCode::ReadOnly,
                "migration may only put or remove owned components",
            ));
        }
    };
    let Some((pkg, _)) = registry.component(cid) else {
        return Err(HostError::new(FaultCode::InvalidId, "unknown component"));
    };
    if pkg != owner {
        return Err(HostError::new(
            FaultCode::ReadOnly,
            "migration cannot modify foreign component schema",
        ));
    }
    Ok(())
}

impl Transaction {
    pub(super) fn effective_record<'a>(
        &'a self,
        store: &'a ComponentStore,
        component: ComponentId,
        entity: EntityId,
    ) -> Option<&'a StoredRecord> {
        if let Some(entry) = self.records.get(&component).and_then(|m| m.get(&entity)) {
            return entry.as_ref();
        }
        if matches!(self.entities.get(&entity), Some(TouchEntity::Despawned)) {
            return None;
        }
        store.table(component)?.records.get(&entity)
    }

    /// What `entity`'s record of `component` is charged as this transaction leaves it.
    pub(super) fn effective_charge(
        &self,
        store: &ComponentStore,
        component: ComponentId,
        entity: EntityId,
    ) -> Option<usize> {
        if let Some(entry) = self.records.get(&component).and_then(|m| m.get(&entity)) {
            return entry.as_ref().map(StoredRecord::charge);
        }
        if matches!(self.entities.get(&entity), Some(TouchEntity::Despawned)) {
            return None;
        }
        store.committed_charge(component, entity)
    }

    /// Whether `entity` holds, as this transaction leaves it, a native record of a component
    /// other than `component`.
    pub(super) fn holds_other_native(
        &self,
        store: &ComponentStore,
        entity: EntityId,
        component: ComponentId,
    ) -> bool {
        let components = self.effective_entity_components(store, entity);
        components
            .into_iter()
            .any(|c| c != component && store.is_native(c))
    }

    pub(super) fn is_live(&self, store: &ComponentStore, entity: EntityId) -> bool {
        match self.entities.get(&entity) {
            None => store.is_live(entity),
            Some(TouchEntity::Despawned) => false,
            Some(TouchEntity::Active { added, removed }) => {
                store
                    .external_component(entity)
                    .is_some_and(|component| !removed.contains(&component))
                    || !added.is_empty()
                    || store
                        .entity_set(entity)
                        .is_some_and(|s| s.difference(removed).next().is_some())
            }
        }
    }

    pub(super) fn effective_entity_components(
        &self,
        store: &ComponentStore,
        entity: EntityId,
    ) -> Vec<ComponentId> {
        let mut set = store.entity_set(entity).cloned().unwrap_or_default();
        set.extend(store.external_component(entity));
        if let Some(TouchEntity::Active { added, removed }) = self.entities.get(&entity) {
            for cid in removed {
                set.remove(cid);
            }
            set.extend(added.iter().copied());
        }
        set.into_iter().collect()
    }

    pub(super) fn stage_put(
        &mut self,
        store: &ComponentStore,
        undo: &mut BatchUndo,
        owner: &str,
        entity: EntityId,
        component: ComponentId,
        rec: StoredRecord,
    ) {
        undo.save_package(self, owner);
        undo.save_record(self, component, entity);
        undo.save_entity(self, entity);
        let was_live = self.is_live(store, entity);
        let old_charge = self.effective_charge(store, component, entity).unwrap_or(0) as isize;
        let diff = rec.charge() as isize - old_charge;
        self.session_delta += diff;
        *self.package_deltas.entry(owner.to_owned()).or_default() += diff;
        self.records
            .entry(component)
            .or_default()
            .insert(entity, Some(rec));
        let store_had = store.holds(entity, component);
        let touch = self
            .entities
            .entry(entity)
            .or_insert_with(|| TouchEntity::Active {
                added: BTreeSet::new(),
                removed: BTreeSet::new(),
            });
        if let TouchEntity::Active { added, removed } = touch {
            removed.remove(&component);
            if !store_had {
                added.insert(component);
            }
        }
        if !was_live && self.is_live(store, entity) {
            self.live_delta += 1;
        }
    }

    pub(super) fn stage_remove(
        &mut self,
        store: &ComponentStore,
        undo: &mut BatchUndo,
        owner: &str,
        entity: EntityId,
        component: ComponentId,
    ) {
        undo.save_package(self, owner);
        undo.save_record(self, component, entity);
        undo.save_entity(self, entity);
        let was_live = self.is_live(store, entity);
        let old_charge = self.effective_charge(store, component, entity).unwrap_or(0) as isize;
        self.session_delta -= old_charge;
        *self.package_deltas.entry(owner.to_owned()).or_default() -= old_charge;
        self.records
            .entry(component)
            .or_default()
            .insert(entity, None);
        let store_had = store.holds(entity, component);
        if let Some(TouchEntity::Active { added, removed }) = self.entities.get_mut(&entity) {
            added.remove(&component);
            if store_had {
                removed.insert(component);
            }
        } else if store_had {
            self.entities.insert(
                entity,
                TouchEntity::Active {
                    added: BTreeSet::new(),
                    removed: BTreeSet::from([component]),
                },
            );
        }
        if was_live && !self.is_live(store, entity) {
            self.live_delta -= 1;
        }
    }
}
