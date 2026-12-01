use crate::package::Registry;
use noumena_mod_sdk::{
    Bounds, ComponentId, Coord, EntityId, FaultCode, HostError, HostResult,
    schema::{Animal, Plant, Schema, SchemaKind},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct StoredRecord {
    pub payload: Vec<u8>,
    pub position: Option<Coord>,
    pub next_update: Option<u64>,
}

impl StoredRecord {
    pub fn charge(&self) -> usize {
        charge_for(self.payload.len())
    }
}

pub(super) const fn charge_for(payload_len: usize) -> usize {
    super::RECORD_OVERHEAD_BYTES + payload_len
}

#[derive(Clone, Debug, Default)]
pub(super) struct ComponentTable {
    pub records: BTreeMap<EntityId, StoredRecord>,
    pub by_due: BTreeSet<(u64, EntityId)>,
}

impl ComponentTable {
    pub fn insert(&mut self, entity: EntityId, record: StoredRecord) -> Option<StoredRecord> {
        let next_due = record.next_update;
        let prev = self.records.insert(entity, record);
        if let Some(old_due) = prev.as_ref().and_then(|r| r.next_update) {
            self.by_due.remove(&(old_due, entity));
        }
        if let Some(due) = next_due {
            self.by_due.insert((due, entity));
        }
        prev
    }

    pub fn remove(&mut self, entity: EntityId) -> Option<StoredRecord> {
        let prev = self.records.remove(&entity)?;
        if let Some(old_due) = prev.next_update {
            self.by_due.remove(&(old_due, entity));
        }
        Some(prev)
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

pub(super) fn validate_record<'a>(
    registry: &'a Registry,
    component: ComponentId,
    payload: &[u8],
) -> HostResult<(&'a str, Schema, StoredRecord)> {
    let Some((owner, schema)) = registry.component(component) else {
        return Err(HostError::new(FaultCode::InvalidId, "unknown component"));
    };
    let record = match schema.kind {
        SchemaKind::Plant => {
            let plant = Plant::decode(payload)?;
            let Some(sp) = registry.species(plant.species) else {
                return Err(HostError::new(
                    FaultCode::InvalidId,
                    "unknown plant species",
                ));
            };
            if sp.component != component {
                return Err(HostError::new(
                    FaultCode::InvalidTransition,
                    "species does not match plant component",
                ));
            }
            StoredRecord {
                payload: payload.to_vec(),
                position: Some(plant.position),
                next_update: Some(plant.next_update),
            }
        }
        SchemaKind::Animal => {
            let animal = Animal::decode(payload)?;
            let Some(sp) = registry.species(animal.species) else {
                return Err(HostError::new(
                    FaultCode::InvalidId,
                    "unknown animal species",
                ));
            };
            if sp.component != component {
                return Err(HostError::new(
                    FaultCode::InvalidTransition,
                    "species does not match animal component",
                ));
            }
            StoredRecord {
                payload: payload.to_vec(),
                position: Some(animal.position),
                next_update: Some(animal.next_update),
            }
        }
        SchemaKind::Opaque => {
            if payload.len() > schema.max_bytes as usize {
                return Err(HostError::new(
                    FaultCode::Limit,
                    "component payload exceeds schema max_bytes",
                ));
            }
            StoredRecord {
                payload: payload.to_vec(),
                position: None,
                next_update: None,
            }
        }
    };
    Ok((owner, schema, record))
}

pub(super) const fn in_bounds(pos: Coord, bounds: Bounds) -> bool {
    pos.x >= bounds.min.x
        && pos.x < bounds.max.x
        && pos.y >= bounds.min.y
        && pos.y < bounds.max.y
        && pos.z >= bounds.min.z
        && pos.z < bounds.max.z
}
