//! Admission of a disposable candidate. Migration may inspect an owner's bounded old bytes.
//! Only fully validated candidates can be used in a live session.
use super::{
    ComponentStore,
    table::{StoredRecord, validate_record},
};
use crate::package::Registry;
use noumena_mod_sdk::{
    ComponentId, EntityId,
    abi::{MAX_CALL_BYTES, MAX_ENTITIES, MAX_PACKAGE_COMPONENT_BYTES, MAX_SESSION_COMPONENT_BYTES},
};
use noumena_save::mods::Row;
use std::collections::BTreeSet;

impl ComponentStore {
    pub fn saved_rows(&self) -> Vec<Row> {
        self.components()
            .flat_map(|component| {
                self.records(component).map(move |(entity, payload)| Row {
                    component: component.0,
                    entity: entity.get(),
                    payload: payload.to_vec(),
                })
            })
            .collect()
    }

    /// Add rows to a candidate already accounting for every native record. On error discard it.
    pub fn restore_rows(
        &mut self,
        registry: &Registry,
        rows: Vec<Row>,
        migrating: &BTreeSet<String>,
    ) -> Result<(), String> {
        self.page = Default::default();
        let mut prev = None;
        for row in rows {
            let key = (row.component, row.entity);
            let component = ComponentId(row.component);
            let entity = EntityId::new(row.entity).map_err(|e| e.to_string())?;
            if prev >= Some(key)
                || row.entity > self.last_id
                || self.is_native(component)
                || self.holds(entity, component)
            {
                return Err(format!(
                    "duplicate, unordered, native or unissued saved component {key:?}"
                ));
            }
            prev = Some(key);
            let (owner, _) = registry
                .component(component)
                .ok_or("missing saved component definition")?;
            if row.payload.len() > MAX_CALL_BYTES {
                return Err("saved row exceeds call limit".into());
            }
            let rec = if migrating.contains(owner) {
                StoredRecord {
                    payload: row.payload,
                    position: None,
                    next_update: None,
                }
            } else {
                validate_record(registry, component, &row.payload)
                    .map_err(|e| e.to_string())?
                    .2
            };
            let charge = rec.charge();
            *self.package_bytes.entry(owner.to_owned()).or_default() += charge;
            self.session_bytes += charge;
            self.tables
                .entry(component)
                .or_default()
                .insert(entity, rec);
            self.link(entity, component);
            if self.package_bytes(owner) > MAX_PACKAGE_COMPONENT_BYTES
                || self.session_bytes > MAX_SESSION_COMPONENT_BYTES
                || self.live_entity_count() > MAX_ENTITIES
            {
                return Err(format!("saved component storage exceeds quota for {owner}"));
            }
        }
        Ok(())
    }

    pub fn validate_restored(&self, registry: &Registry) -> Result<(), String> {
        if self.live_entity_count() > MAX_ENTITIES
            || self.session_bytes > MAX_SESSION_COMPONENT_BYTES
            || self
                .package_bytes
                .values()
                .any(|&n| n > MAX_PACKAGE_COMPONENT_BYTES)
        {
            return Err("saved candidate exceeds component storage quotas".into());
        }
        for component in self.components() {
            for (_, bytes) in self.records(component) {
                validate_record(registry, component, bytes).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}
