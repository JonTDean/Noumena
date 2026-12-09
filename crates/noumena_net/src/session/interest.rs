//! Per-client spatial interest bounds and canonical visible-state hashing for desync checks.

use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::Xxh3;

/// Half-open tile volume `[min, max)` that a client is currently viewing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewBounds {
    pub min: [i32; 3],
    pub max: [i32; 3],
}

impl ViewBounds {
    #[must_use]
    pub const fn new(min: [i32; 3], max: [i32; 3]) -> Self {
        Self { min, max }
    }

    #[must_use]
    pub const fn contains(&self, pos: [i32; 3]) -> bool {
        pos[0] >= self.min[0]
            && pos[0] < self.max[0]
            && pos[1] >= self.min[1]
            && pos[1] < self.max[1]
            && pos[2] >= self.min[2]
            && pos[2] < self.max[2]
    }
}

/// Peeks a 3D `Coord` stored right after a 4-byte magic prefix (`PW01`, `BP01`, `IS01`, `ZN01`).
#[must_use]
pub fn peek_record_pos(bytes: &[u8]) -> Option<[i32; 3]> {
    if bytes.len() < 16 {
        return None;
    }
    Some([
        i32::from_le_bytes(bytes[4..8].try_into().ok()?),
        i32::from_le_bytes(bytes[8..12].try_into().ok()?),
        i32::from_le_bytes(bytes[12..16].try_into().ok()?),
    ])
}

/// Peeks an `EV01` active event center stored at bytes `8..20`.
#[must_use]
pub fn peek_event_pos(bytes: &[u8]) -> Option<[i32; 3]> {
    if bytes.len() < 20 || !bytes.starts_with(b"EV01") {
        return None;
    }
    Some([
        i32::from_le_bytes(bytes[8..12].try_into().ok()?),
        i32::from_le_bytes(bytes[12..16].try_into().ok()?),
        i32::from_le_bytes(bytes[16..20].try_into().ok()?),
    ])
}

/// Canonical XXH3-64 hash over everything a client can see inside its `ViewBounds`.
/// Both server and client invoke this exact function to prove zero desync.
#[must_use]
pub fn visible_state_hash(
    bounds: ViewBounds,
    slices: &[([i32; 3], &[u32])],
    pawns: &[(u64, &[u8])],
    events: &[(u64, &[u8])],
) -> u64 {
    let mut h = Xxh3::new();
    h.update(b"NVSH01");
    for v in bounds.min.into_iter().chain(bounds.max) {
        h.update(&v.to_le_bytes());
    }
    let mut sorted_slices: Vec<([i32; 3], &[u32])> = slices.to_vec();
    sorted_slices.sort_by_key(|(k, _)| *k);
    h.update(&(sorted_slices.len() as u32).to_le_bytes());
    for (key, tiles) in sorted_slices {
        for v in key {
            h.update(&v.to_le_bytes());
        }
        h.update(&(tiles.len() as u32).to_le_bytes());
        for &t in tiles {
            h.update(&t.to_le_bytes());
        }
    }
    let mut vis_pawns: Vec<(u64, &[u8])> = pawns
        .iter()
        .copied()
        .filter(|(_, raw)| peek_record_pos(raw).is_some_and(|p| bounds.contains(p)))
        .collect();
    vis_pawns.sort_by_key(|(id, _)| *id);
    h.update(&(vis_pawns.len() as u32).to_le_bytes());
    for (id, raw) in vis_pawns {
        h.update(&id.to_le_bytes());
        h.update(&(raw.len() as u32).to_le_bytes());
        h.update(raw);
    }
    let mut vis_events: Vec<(u64, &[u8])> = events
        .iter()
        .copied()
        .filter(|(_, raw)| peek_event_pos(raw).is_some_and(|p| bounds.contains(p)))
        .collect();
    vis_events.sort_by_key(|(id, _)| *id);
    h.update(&(vis_events.len() as u32).to_le_bytes());
    for (id, raw) in vis_events {
        h.update(&id.to_le_bytes());
        h.update(&(raw.len() as u32).to_le_bytes());
        h.update(raw);
    }
    h.digest()
}
