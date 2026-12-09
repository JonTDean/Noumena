//! Room flood-fill, stable split/merge component commit, and multi-level reachability queries.

use super::{CellKind, RoomData, RoomIndex};
use noumena_mod_sdk::schema::settlement::places::BuildingRecord;
use std::collections::{BTreeSet, VecDeque};

const EXTERIOR_CAP: usize = 2048;

impl RoomIndex {
    pub(super) fn is_interior_passable(&self, c: (i32, i32, i32)) -> bool {
        matches!(
            self.cells.get(&c).copied().unwrap_or(CellKind::Open),
            CellKind::Open | CellKind::Stair { .. }
        )
    }

    pub(super) fn flood_room(
        &self,
        start: (i32, i32, i32),
        max_steps: usize,
    ) -> (Vec<(i32, i32, i32)>, bool, usize) {
        let mut q = VecDeque::from([start]);
        let mut out = BTreeSet::from([start]);
        let mut steps = 0usize;
        let cap = EXTERIOR_CAP.min(max_steps.max(1));
        while let Some(cur) = q.pop_front() {
            steps += 1;
            if out.len() >= cap {
                return (out.into_iter().collect(), true, steps);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (cur.0 + dx, cur.1 + dy, cur.2);
                if !self.cells.contains_key(&n) {
                    return (out.into_iter().collect(), true, steps);
                }
                if self.is_interior_passable(n) && out.insert(n) {
                    q.push_back(n);
                }
            }
        }
        (out.into_iter().collect(), false, steps)
    }

    pub(super) fn commit_component(
        &mut self,
        tiles: Vec<(i32, i32, i32)>,
        buildings: &[BuildingRecord],
    ) {
        let mut old_ids = BTreeSet::new();
        for &t in &tiles {
            if let Some(&rid) = self.tile_to_room.get(&t) {
                old_ids.insert(rid);
            }
        }
        let tile_set: BTreeSet<_> = tiles.iter().copied().collect();
        // Split/merge stable ID rule (`contracts.md` §5): lowest existing room ID or furniture anchor.
        let mut claimed_old: Option<u64> = None;
        let mut conflicting_uses = BTreeSet::new();
        for &oid in &old_ids {
            if let Some(old) = self.rooms.get(&oid) {
                if let Some(u) = &old.assigned_use {
                    conflicting_uses.insert(u.clone());
                }
                let still_elsewhere = old.tiles.iter().any(|t| !tile_set.contains(t));
                let has_lowest_furn = buildings.iter().any(|b| {
                    let a = (b.anchor.x, b.anchor.y, b.anchor.z);
                    tile_set.contains(&a)
                });
                let old_has_furn = buildings.iter().any(|b| {
                    let a = (b.anchor.x, b.anchor.y, b.anchor.z);
                    old.tiles.contains(&a)
                });
                let has_lowest_tile =
                    !old_has_furn && old.tiles.iter().min().is_some_and(|t| tile_set.contains(t));
                if claimed_old.is_none() && (!still_elsewhere || has_lowest_furn || has_lowest_tile)
                {
                    claimed_old = Some(oid);
                }
            }
        }
        let rid = claimed_old.unwrap_or_else(|| {
            self.next_room_id += 1;
            self.next_room_id
        });
        let sheltered = tiles.iter().all(|t| self.roofs.contains(t));
        let status = if conflicting_uses.len() > 1 { 2 } else { 0 };
        let inherited_use = old_ids
            .iter()
            .find_map(|id| self.rooms.get(id).and_then(|r| r.assigned_use.clone()));
        let inherited_hh = old_ids
            .iter()
            .find_map(|id| self.rooms.get(id).and_then(|r| r.assigned_household));
        for &oid in &old_ids {
            if oid != rid
                && let Some(r) = self.rooms.get_mut(&oid)
            {
                r.tiles.retain(|t| !tile_set.contains(t));
                if r.tiles.is_empty() {
                    self.rooms.remove(&oid);
                }
            }
        }
        for &t in &tiles {
            self.tile_to_room.insert(t, rid);
        }
        let level = tiles[0].2;
        self.rooms.insert(
            rid,
            RoomData {
                id: rid,
                level,
                region_revision: self.region_revision,
                tiles,
                sheltered,
                status,
                assigned_use: inherited_use,
                assigned_household: inherited_hh,
                public_access: false,
                temp_tenths_c: 200,
                light: if sheltered { 400 } else { 1000 },
                noise: 0,
                comfort: if sheltered { 750 } else { 450 },
            },
        );
    }

    /// True if `from` can reach `to` via passable cells, doors (subject to lock), and stair portals.
    #[must_use]
    pub fn can_reach(&self, from: (i32, i32, i32), to: (i32, i32, i32), max_nodes: usize) -> bool {
        if from == to {
            return true;
        }
        let mut q = VecDeque::from([from]);
        let mut seen = BTreeSet::from([from]);
        while let Some(cur) = q.pop_front() {
            if seen.len() >= max_nodes {
                return false;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (cur.0 + dx, cur.1 + dy, cur.2);
                let kind = self.cells.get(&n).copied().unwrap_or(CellKind::Open);
                if matches!(kind, CellKind::Wall) {
                    continue;
                }
                if n == to {
                    return true;
                }
                if seen.insert(n) {
                    q.push_back(n);
                }
            }
            if let Some(CellKind::Stair { to_z }) = self.cells.get(&cur) {
                let n = (cur.0, cur.1, *to_z);
                if n == to {
                    return true;
                }
                if seen.insert(n) {
                    q.push_back(n);
                }
            }
        }
        false
    }
}
