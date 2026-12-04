//! Committed maps every system's paths share, across ticks. Optional: a path's outcome and
//! charges are the same cold, warm or cleared, as the invocation's ledger charges a domain
//! whether or not its map is kept. A map is kept while its revisions are current, and maps are
//! given up oldest first.
#[cfg(test)]
mod tests;

use super::Domain;
use super::fifo::Fifo;
use bevy_ecs::prelude::Resource;
use noumena_navigation::NavigationMap;
use noumena_world::ChunkStore;
use std::sync::Arc;

/// The committed maps kept, at most 512 and 512 MiB of them.
#[derive(Resource, Debug)]
pub struct PathCache {
    maps: Fifo<Domain, Arc<NavigationMap>>,
    /// The maps served since the cache was made.
    served: u64,
}

impl Default for PathCache {
    fn default() -> Self {
        Self {
            maps: Fifo::new(512, 512 << 20),
            served: 0,
        }
    }
}

impl PathCache {
    /// The committed map of `domain`, if one is kept and current in `store`. One that is not
    /// is given up.
    pub fn map(&mut self, domain: &Domain, store: &ChunkStore) -> Option<Arc<NavigationMap>> {
        let map = self.maps.get(domain)?;
        if map.is_current(store) {
            self.served += 1;
            return Some(map.clone());
        }
        self.maps.remove(domain);
        None
    }

    /// Keeps `map`, just built from the committed terrain, as `domain`'s. Maps an open ledger
    /// holds are pinned; if only they could make room, it is not kept.
    pub fn keep(&mut self, domain: Domain, map: &Arc<NavigationMap>) {
        self.maps.remove(&domain);
        let pinned = |kept: &Arc<NavigationMap>| Arc::strong_count(kept) > 1;
        self.maps
            .insert(domain, map.clone(), map.logical_bytes(), pinned);
    }

    /// The maps kept.
    #[doc(hidden)]
    pub fn kept(&self) -> usize {
        self.maps.len()
    }

    /// The maps served since the cache was made.
    #[doc(hidden)]
    pub fn served(&self) -> u64 {
        self.served
    }
}
