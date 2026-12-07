pub(super) mod page;
use super::{TouchEntity, Transaction};
use crate::{
    package::Registry,
    storage::{ComponentStore, EventLog, table::StoredRecord},
};
use noumena_mod_sdk::{
    Batch, EntityId, FaultCode, HostError, HostResult, Query,
    abi::{Record, encode_records},
    guest::{Event, EventQuery},
    schema::SchemaKind,
};
use std::{
    collections::BTreeSet,
    ops::Bound::{Excluded, Unbounded},
};

impl Transaction {
    pub fn query(
        &self,
        store: &ComponentStore,
        registry: &Registry,
        query: Query,
    ) -> HostResult<Batch> {
        query.validate()?;
        let Some((_, schema)) = registry.component(query.component) else {
            return Err(HostError::new(FaultCode::InvalidId, "unknown component"));
        };
        if schema.kind == SchemaKind::Opaque && (query.due.is_some() || query.bounds.is_some()) {
            return Err(HostError::new(
                FaultCode::InvalidTransition,
                "opaque component has no deadline or spatial index",
            ));
        }
        let committed = self.command_count() == 0
            && query.due.is_none()
            && query.bounds.is_none()
            && query.limit >= 64;
        if committed && let Some(batch) = store.page.get(query, schema.version) {
            return Ok(batch);
        }
        let limit = query.limit as usize;
        let candidates = self.collect_candidates(store, query, limit + 1);
        let has_more = candidates.len() > limit;
        let selected = &candidates[..candidates.len().min(limit)];
        let next = has_more.then(|| selected.last().expect("positive limit").0);
        let refs: Vec<_> = selected
            .iter()
            .map(|(entity, rec)| Record {
                entity: *entity,
                payload: &rec.payload,
            })
            .collect();
        let bytes = encode_records(query.component, schema.version, &refs)?;
        let batch = Batch { bytes, next };
        if committed {
            store.page.keep(query, schema.version, &batch, &refs);
        }
        Ok(batch)
    }

    pub fn events(
        &self,
        events: &EventLog,
        registry: &Registry,
        query: EventQuery,
    ) -> HostResult<Vec<Event>> {
        events.query_with_staged(registry, query, Some((self.tick, &self.events)))
    }

    fn collect_candidates<'a>(
        &'a self,
        store: &'a ComponentStore,
        query: Query,
        cap: usize,
    ) -> Vec<(EntityId, &'a StoredRecord)> {
        let matches = |rec: &StoredRecord| {
            query
                .due
                .is_none_or(|d| rec.next_update.is_some_and(|t| t <= d))
                && query
                    .bounds
                    .is_none_or(|b| rec.position.is_some_and(|p| b.contains(p)))
        };
        if let Some(due_tick) = query.due
            && let Some(table) = store.table(query.component)
            && table.records.len() > cap.saturating_mul(8)
            && let Some(sparse) = self.try_sparse_due(
                store,
                query,
                cap,
                due_tick,
                table.records.len() / 4,
                &matches,
            )
        {
            return sparse;
        }
        let mut out = Vec::new();
        let mut c_iter = store
            .table(query.component)
            .map(|t| t.records.range((Excluded(query.after), Unbounded)))
            .into_iter()
            .flatten()
            .peekable();
        let mut s_iter = self
            .records
            .get(&query.component)
            .map(|m| m.range((Excluded(query.after), Unbounded)))
            .into_iter()
            .flatten()
            .peekable();
        while out.len() < cap {
            let next_pair = match (c_iter.peek(), s_iter.peek()) {
                (Some(&(cid, _)), Some(&(sid, _))) if sid < cid => {
                    let (&eid, opt) = s_iter.next().unwrap();
                    opt.as_ref().map(|r| (eid, r))
                }
                (Some(&(cid, _)), Some(&(sid, _))) if sid == cid => {
                    c_iter.next();
                    let (&eid, opt) = s_iter.next().unwrap();
                    opt.as_ref().map(|r| (eid, r))
                }
                (Some(_), _) => {
                    let (&eid, rec) = c_iter.next().unwrap();
                    (!matches!(self.entities.get(&eid), Some(TouchEntity::Despawned)))
                        .then_some((eid, rec))
                }
                (None, Some(_)) => {
                    let (&eid, opt) = s_iter.next().unwrap();
                    opt.as_ref().map(|r| (eid, r))
                }
                (None, None) => break,
            };
            if let Some((eid, rec)) = next_pair
                && matches(rec)
            {
                out.push((eid, rec));
            }
        }
        out
    }

    fn try_sparse_due<'a>(
        &'a self,
        store: &'a ComponentStore,
        query: Query,
        cap: usize,
        due_tick: u64,
        step_budget: usize,
        matches: &impl Fn(&StoredRecord) -> bool,
    ) -> Option<Vec<(EntityId, &'a StoredRecord)>> {
        let table = store.table(query.component)?;
        let due_range = table
            .by_due
            .range(..=(due_tick, EntityId::new(u64::MAX).unwrap()));
        let mut ids = BTreeSet::new();
        let mut push_bounded = |eid: EntityId| {
            if ids.len() == cap {
                if ids.last().is_some_and(|&max| eid >= max) {
                    return;
                }
                ids.pop_last();
            }
            ids.insert(eid);
        };
        let staged_map = self.records.get(&query.component);
        for (steps, &(_, eid)) in due_range.enumerate() {
            if steps > step_budget {
                // High due density: fall back to the zero-allocation streaming merge-join.
                return None;
            }
            if eid <= query.after
                || staged_map.is_some_and(|m| m.contains_key(&eid))
                || matches!(self.entities.get(&eid), Some(TouchEntity::Despawned))
            {
                continue;
            }
            if let Some(rec) = self.effective_record(store, query.component, eid)
                && matches(rec)
            {
                push_bounded(eid);
            }
        }
        if let Some(staged) = staged_map {
            for (&eid, opt) in staged.range((Excluded(query.after), Unbounded)) {
                if let Some(rec) = opt
                    && matches(rec)
                {
                    push_bounded(eid);
                }
            }
        }
        Some(
            ids.into_iter()
                .filter_map(|eid| {
                    self.effective_record(store, query.component, eid)
                        .map(|r| (eid, r))
                })
                .collect(),
        )
    }
}
