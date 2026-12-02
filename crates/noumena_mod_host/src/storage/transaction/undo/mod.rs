use super::{TouchEntity, Transaction};
use crate::storage::table::StoredRecord;
use noumena_mod_sdk::{ComponentId, Coord, EntityId};
use std::collections::BTreeMap;

type PriorRecord = Option<Option<StoredRecord>>;

/// Per-batch checkpoint recording only keys first touched in the active batch.
pub(in crate::storage::transaction) struct BatchUndo {
    base_last_id: Option<u64>,
    next_last_id: Option<u64>,
    command_count: usize,
    live_delta: isize,
    session_delta: isize,
    event_bytes_delta: usize,
    events_len: usize,
    terrain_len: usize,
    packages: BTreeMap<String, Option<isize>>,
    records: BTreeMap<(ComponentId, EntityId), PriorRecord>,
    entities: BTreeMap<EntityId, Option<TouchEntity>>,
    terrain: BTreeMap<Coord, Option<u32>>,
}

impl BatchUndo {
    pub fn capture(tx: &Transaction) -> Self {
        Self {
            base_last_id: tx.base_last_id,
            next_last_id: tx.next_last_id,
            command_count: tx.command_count,
            live_delta: tx.live_delta,
            session_delta: tx.session_delta,
            event_bytes_delta: tx.event_bytes_delta,
            events_len: tx.events.len(),
            terrain_len: tx.terrain_edits.len(),
            packages: BTreeMap::new(),
            records: BTreeMap::new(),
            entities: BTreeMap::new(),
            terrain: BTreeMap::new(),
        }
    }

    pub fn save_package(&mut self, tx: &Transaction, pkg: &str) {
        if !self.packages.contains_key(pkg) {
            self.packages
                .insert(pkg.to_owned(), tx.package_deltas.get(pkg).copied());
        }
    }

    pub fn save_record(&mut self, tx: &Transaction, cid: ComponentId, eid: EntityId) {
        self.records
            .entry((cid, eid))
            .or_insert_with(|| tx.records.get(&cid).and_then(|m| m.get(&eid)).cloned());
    }

    pub fn save_entity(&mut self, tx: &Transaction, eid: EntityId) {
        self.entities
            .entry(eid)
            .or_insert_with(|| tx.entities.get(&eid).cloned());
    }

    pub fn save_terrain(&mut self, tx: &Transaction, pos: Coord) {
        self.terrain
            .entry(pos)
            .or_insert_with(|| tx.terrain_overlay.get(&pos).copied());
    }
}

impl Transaction {
    pub(super) fn rollback(&mut self, undo: BatchUndo) {
        self.base_last_id = undo.base_last_id;
        self.next_last_id = undo.next_last_id;
        self.command_count = undo.command_count;
        self.live_delta = undo.live_delta;
        self.session_delta = undo.session_delta;
        self.event_bytes_delta = undo.event_bytes_delta;
        self.events.truncate(undo.events_len);
        self.terrain_edits.truncate(undo.terrain_len);
        for (pkg, prev) in undo.packages {
            match prev {
                Some(v) => {
                    self.package_deltas.insert(pkg, v);
                }
                None => {
                    self.package_deltas.remove(&pkg);
                }
            }
        }
        for ((cid, eid), prev) in undo.records {
            match prev {
                Some(v) => {
                    self.records.entry(cid).or_default().insert(eid, v);
                }
                None => {
                    if let Some(m) = self.records.get_mut(&cid) {
                        m.remove(&eid);
                        if m.is_empty() {
                            self.records.remove(&cid);
                        }
                    }
                }
            }
        }
        for (eid, prev) in undo.entities {
            match prev {
                Some(v) => {
                    self.entities.insert(eid, v);
                }
                None => {
                    self.entities.remove(&eid);
                }
            }
        }
        for (pos, prev) in undo.terrain {
            match prev {
                Some(v) => {
                    self.terrain_overlay.insert(pos, v);
                }
                None => {
                    self.terrain_overlay.remove(&pos);
                }
            }
        }
    }
}
