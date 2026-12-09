//! Pinned, bounded read-only inspector pagination (`contracts.md` §8):
//! <= 128 rows & <= 64 KiB/page, 2 snapshots/session LRU, 3,600-tick expiry, `QueryTooBroad`.

use super::SettlementEngine;
use super::query_rows::collect_rows;
use noumena_mod_sdk::schema::settlement::{
    Completeness, MAX_PAGE_BYTES, MAX_PAGE_ROWS, QueryPage, QueryRequest, QueryRow, QuerySection,
    Revision, RuleError,
};
use std::collections::BTreeMap;

pub const MAX_SNAPSHOTS_PER_SESSION: usize = 2;
pub const MAX_SNAPSHOT_ROWS: usize = 4096;
pub const SNAPSHOT_TTL_TICKS: u64 = 3_600;

#[derive(Clone, Debug)]
struct PinnedSnapshot {
    id: u64,
    session: u64,
    colony: u64,
    section: QuerySection,
    created_tick: u64,
    last_used_tick: u64,
    revision: Revision,
    rows: Vec<QueryRow>,
}

/// Presentation-only session snapshot cache (excluded from saves and authoritative state hashes).
#[derive(Clone, Debug, Default)]
pub struct QueryCache {
    next_id: u64,
    snapshots: BTreeMap<u64, PinnedSnapshot>,
}

impl QueryCache {
    /// Serves one bounded page (`<= 128` rows, `<= 64 KiB`) from a pinned snapshot without
    /// requiring simulation pause (`validation.md` §5).
    pub fn query(
        &mut self,
        engine: &SettlementEngine,
        req: &QueryRequest,
    ) -> Result<QueryPage, RuleError> {
        let now = engine.tick;
        // Expire stale snapshots past 3,600 ticks.
        self.snapshots
            .retain(|_, s| now.saturating_sub(s.created_tick) < SNAPSHOT_TTL_TICKS);

        let (snap_id, offset) = if let Some((sid, off)) = req.cursor {
            let snap = self
                .snapshots
                .get_mut(&sid)
                .ok_or(RuleError::SnapshotExpired)?;
            if snap.session != req.session.0
                || snap.colony != req.colony.0
                || snap.section != req.section
            {
                return Err(RuleError::Unauthorized);
            }
            snap.last_used_tick = now;
            (sid, off as usize)
        } else {
            let rows = collect_rows(engine, req)?;
            if rows.len() > MAX_SNAPSHOT_ROWS {
                return Err(RuleError::QueryTooBroad);
            }
            // Enforce per-session LRU limit of 2 pinned snapshots.
            let mut owned: Vec<(u64, u64)> = self
                .snapshots
                .values()
                .filter(|s| s.session == req.session.0)
                .map(|s| (s.id, s.last_used_tick))
                .collect();
            while owned.len() >= MAX_SNAPSHOTS_PER_SESSION {
                owned.sort_by_key(|&(_, t)| t);
                let evict = owned.remove(0).0;
                self.snapshots.remove(&evict);
            }
            self.next_id += 1;
            let sid = self.next_id;
            self.snapshots.insert(
                sid,
                PinnedSnapshot {
                    id: sid,
                    session: req.session.0,
                    colony: req.colony.0,
                    section: req.section,
                    created_tick: now,
                    last_used_tick: now,
                    revision: Revision(engine.revision),
                    rows,
                },
            );
            (sid, 0)
        };

        let snap = &self.snapshots[&snap_id];
        let limit = usize::from(req.limit).clamp(1, MAX_PAGE_ROWS);
        let mut page_rows = Vec::new();
        let mut bytes = 64usize;
        let mut idx = offset;
        while idx < snap.rows.len() && page_rows.len() < limit {
            let row = &snap.rows[idx];
            let est = 32 + row.label.len() + row.detail.len();
            if bytes + est > MAX_PAGE_BYTES && !page_rows.is_empty() {
                break;
            }
            bytes += est;
            page_rows.push(row.clone());
            idx += 1;
        }
        let (next_cursor, completeness) = if idx < snap.rows.len() {
            (Some((snap_id, idx as u32)), Completeness::MoreAvailable)
        } else {
            (None, Completeness::Complete)
        };
        Ok(QueryPage {
            revision: snap.revision,
            tick: snap.created_tick,
            rows: page_rows,
            next_cursor,
            completeness,
        })
    }
}
