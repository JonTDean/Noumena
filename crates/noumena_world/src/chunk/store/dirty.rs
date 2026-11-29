//! Deduplicated dirty-level masks, with round-robin work across chunks and their levels.

use std::collections::{BTreeMap, VecDeque, btree_map::Entry};

use crate::ChunkCoord;

#[derive(Clone, Copy, Debug)]
struct Pending {
    levels: u16,
    next: u32,
}

#[derive(Default, Debug)]
pub(super) struct DirtyLevels {
    chunks: BTreeMap<ChunkCoord, Pending>,
    queue: VecDeque<ChunkCoord>,
}

impl DirtyLevels {
    pub fn mark(&mut self, coord: ChunkCoord, levels: u16) {
        match self.chunks.entry(coord) {
            Entry::Occupied(mut pending) => pending.get_mut().levels |= levels,
            Entry::Vacant(slot) => {
                slot.insert(Pending { levels, next: 0 });
                self.queue.push_back(coord);
            }
        }
    }

    pub fn pending(&self, coord: ChunkCoord) -> u16 {
        self.chunks.get(&coord).map_or(0, |pending| pending.levels)
    }

    pub fn take_next(&mut self) -> Option<(ChunkCoord, u32)> {
        let coord = self.queue.pop_front()?;
        let pending = self
            .chunks
            .get_mut(&coord)
            .expect("queued chunk has dirty levels");
        let rotated = pending.levels.rotate_right(pending.next).trailing_zeros();
        let level = (rotated + pending.next) % u16::BITS;
        pending.levels &= !(1 << level);
        if pending.levels == 0 {
            self.chunks.remove(&coord);
        } else {
            pending.next = (level + 1) % u16::BITS;
            self.queue.push_back(coord);
        }
        Some((coord, level))
    }

    pub fn take_all(&mut self) -> Vec<(ChunkCoord, u16)> {
        self.queue.clear();
        std::mem::take(&mut self.chunks)
            .into_iter()
            .map(|(coord, pending)| (coord, pending.levels))
            .collect()
    }
}
