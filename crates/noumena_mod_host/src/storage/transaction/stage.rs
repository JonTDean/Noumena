use super::{TouchEntity, Transaction};
use crate::storage::{ComponentStore, table::StoredRecord};
use noumena_mod_sdk::{ComponentId, EntityId};
use std::collections::BTreeSet;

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

    pub(super) fn is_live(&self, store: &ComponentStore, entity: EntityId) -> bool {
        match self.entities.get(&entity) {
            None => store.is_live(entity),
            Some(TouchEntity::Despawned) => false,
            Some(TouchEntity::Active { added, removed }) => {
                store.is_external(entity)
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
        owner: &str,
        entity: EntityId,
        component: ComponentId,
        rec: StoredRecord,
    ) {
        let was_live = self.is_live(store, entity);
        let old_charge = self
            .effective_record(store, component, entity)
            .map_or(0, StoredRecord::charge) as isize;
        let new_charge = rec.charge() as isize;
        let diff = new_charge - old_charge;
        self.session_delta += diff;
        *self.package_deltas.entry(owner.to_owned()).or_default() += diff;
        self.records
            .entry(component)
            .or_default()
            .insert(entity, Some(rec));
        let store_had = store
            .entity_set(entity)
            .is_some_and(|s| s.contains(&component));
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
        owner: &str,
        entity: EntityId,
        component: ComponentId,
    ) {
        let was_live = self.is_live(store, entity);
        let old_charge = self
            .effective_record(store, component, entity)
            .map_or(0, StoredRecord::charge) as isize;
        self.session_delta -= old_charge;
        *self.package_deltas.entry(owner.to_owned()).or_default() -= old_charge;
        self.records
            .entry(component)
            .or_default()
            .insert(entity, None);
        let store_had = store
            .entity_set(entity)
            .is_some_and(|s| s.contains(&component));
        if let Some(TouchEntity::Active { added, removed }) = self.entities.get_mut(&entity) {
            added.remove(&component);
            if store_had {
                removed.insert(component);
            }
        } else if store_had {
            let mut removed = BTreeSet::new();
            removed.insert(component);
            self.entities.insert(
                entity,
                TouchEntity::Active {
                    added: BTreeSet::new(),
                    removed,
                },
            );
        }
        if was_live && !self.is_live(store, entity) {
            self.live_delta -= 1;
        }
    }
}
