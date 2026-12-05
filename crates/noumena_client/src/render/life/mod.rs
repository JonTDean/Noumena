//! Completed snapshots own the visible IDs. Pages remain private until the final one arrives.
mod draw;
pub(crate) mod presentation;
use super::RenderView;
use bevy::prelude::*;
pub use draw::LifeBatch;
pub(super) use draw::{DrawnLife, draw};
use noumena_server::{EcologyPage, Inhabitant, LIFE_PAGE_SIZE, MAX_SLICE_LIFE};
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};
use std::collections::{BTreeMap, HashMap, HashSet};

type Key = (ChunkCoord, i32);
type Population = BTreeMap<u64, Inhabitant>;

#[derive(Resource, Default)]
pub(super) struct LifeStore {
    slices: HashMap<Key, Population>,
    owners: HashMap<u64, Key>,
    dirty: HashSet<Key>,
    serial: u64,
    partial: Option<(Key, Population)>,
}

impl LifeStore {
    pub(super) fn reset(&mut self) {
        self.dirty.extend(self.slices.keys().copied());
        self.slices.clear();
        self.owners.clear();
        self.partial = None;
        self.serial = 0;
    }

    /// Full terrain precedes all ecology for a newly subscribed slice, including on return.
    pub(super) fn begin_subscription(&mut self, key: Key) {
        self.remove(key);
        if self
            .partial
            .as_ref()
            .is_some_and(|(source, _)| *source == key)
        {
            self.partial = None;
        }
    }

    pub(super) fn receive(&mut self, page: &EcologyPage) {
        let key = (page.coord, page.level);
        // The protocol finishes or cancels each snapshot before beginning the next.
        if page.offset == 0 && page.serial > self.serial {
            self.serial = page.serial;
            self.partial = Some((key, Population::new()));
        }
        if page.serial != self.serial {
            return;
        }
        let Some((source, pending)) = &mut self.partial else {
            return;
        };
        if *source != key
            || pending.len() != page.offset as usize
            || page.occupants.len() > LIFE_PAGE_SIZE
            || (!page.last && page.occupants.len() != LIFE_PAGE_SIZE)
            || pending.len() + page.occupants.len() > MAX_SLICE_LIFE
        {
            self.partial = None;
            return;
        }
        for &record in &page.occupants {
            if record.id == 0
                || i32::from(record.tile) >= CHUNK_SIZE_XY * CHUNK_SIZE_XY
                || pending.insert(record.id, record).is_some()
            {
                self.partial = None;
                return;
            }
        }
        if page.last {
            let (_, next) = self.partial.take().unwrap();
            self.replace(key, next);
        }
    }

    fn replace(&mut self, key: Key, next: Population) {
        if self.slices.get(&key) == Some(&next) {
            return;
        }
        self.remove(key);
        for &id in next.keys() {
            if let Some(old) = self.owners.insert(id, key) {
                let origin = self.slices.get_mut(&old).expect("owner slice");
                origin.remove(&id);
                if origin.is_empty() {
                    self.slices.remove(&old);
                }
                self.dirty.insert(old);
            }
        }
        if !next.is_empty() {
            self.slices.insert(key, next);
            self.dirty.insert(key);
        }
    }

    fn remove(&mut self, key: Key) {
        if let Some(old) = self.slices.remove(&key) {
            for id in old.keys() {
                self.owners.remove(id);
            }
            self.dirty.insert(key);
        }
    }

    fn evict(&mut self, view: RenderView) {
        let departed: Vec<_> = self
            .slices
            .keys()
            .copied()
            .filter(|&(c, z)| !view.contains(c, z))
            .collect();
        for key in departed {
            self.remove(key);
        }
        if self
            .partial
            .as_ref()
            .is_some_and(|((c, z), _)| !view.contains(*c, *z))
        {
            self.partial = None;
        }
    }
}
