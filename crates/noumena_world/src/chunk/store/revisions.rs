//! Disposable change tokens for terrain snapshots. Never serialized, hashed or drained.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use super::ChunkStore;
use crate::{CHUNK_SIZE_Z, ChunkCoord};
use bevy_math::IVec3;

fn fresh() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .expect("walkability revision space exhausted")
}

#[derive(Debug)]
pub(in crate::chunk) struct Revisions {
    initial: u64,
    chunks: BTreeMap<ChunkCoord, [u64; CHUNK_SIZE_Z as usize]>,
}

impl Default for Revisions {
    fn default() -> Self {
        Self {
            initial: fresh(),
            chunks: BTreeMap::new(),
        }
    }
}

impl Revisions {
    pub(super) fn change(&mut self, coord: ChunkCoord, level: i32) {
        self.chunks
            .entry(coord)
            .or_insert([self.initial; CHUNK_SIZE_Z as usize])[level as usize] = fresh();
    }

    pub(super) fn replace(&mut self, coord: ChunkCoord) {
        self.chunks.insert(coord, [fresh(); CHUNK_SIZE_Z as usize]);
    }

    pub(in crate::chunk) fn forget(&mut self, coord: ChunkCoord) {
        self.chunks.remove(&coord);
    }

    pub(super) fn memory_bytes(&self) -> usize {
        self.chunks.len() * size_of::<(ChunkCoord, [u64; CHUNK_SIZE_Z as usize])>()
    }
}

impl ChunkStore {
    /// Opaque equality token for a chunk's absolute level. Distinct stores have independent tokens.
    pub fn walkability_revision(&self, pos: IVec3) -> u64 {
        self.revisions
            .chunks
            .get(&ChunkCoord::of(pos))
            .map_or(self.revisions.initial, |levels| {
                levels[pos.z.rem_euclid(CHUNK_SIZE_Z) as usize]
            })
    }
}
