//! Committed maps every system's paths share, across ticks, and the complete searches made on
//! them. Optional: a path's outcome and charges are the same cold, warm or cleared, as the
//! invocation's ledger charges a domain whether or not its map is kept, and a remembered search
//! answers as the search would. A kept map is served only while its revisions are current,
//! and given up once it is asked for after they change; maps and searches are each given up
//! oldest first, a search with its map.
#[cfg(test)]
mod tests;

use super::Domain;
use super::fifo::Fifo;
use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;
use noumena_navigation::{NavigationMap, PathError};
use noumena_world::ChunkStore;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// A search's domain, start and goal.
pub(super) type Search = (Domain, [i32; 3], [i32; 3]);
/// A complete search's route, or the want of one, and the work it took.
pub(super) type Searched = (Result<Vec<IVec3>, PathError>, usize);

/// The most searches kept on one map, and the most positions of a kept route.
const SEARCHES_PER_MAP: usize = 64;
const ROUTE_POSITIONS: usize = 4096;
/// What a search's places in the cache's three indexes are charged, beside its route: a fixed,
/// logical charge above the some 210 bytes their entries hold. With their trees' nodes half
/// empty and their queues at twice their length, they hold under 512 bytes a search: at most
/// 4 MiB more than charged over the 16,384 searches the cap allows.
const SEARCH_BYTES: usize = 256;

/// The committed maps kept, at most 512 and 512 MiB of them; and the searches made on them, at
/// most 16,384 and 32 MiB, a route's positions and a fixed 256 bytes each.
#[derive(Resource, Debug)]
pub struct PathCache {
    maps: Fifo<Domain, Arc<NavigationMap>>,
    searches: Fifo<Search, Searched>,
    by_map: BTreeMap<Domain, VecDeque<Search>>,
    /// The maps served and the searches answered since the cache was made.
    served: (u64, u64),
}

impl Default for PathCache {
    fn default() -> Self {
        Self {
            maps: Fifo::new(512, 512 << 20),
            searches: Fifo::new(16_384, 32 << 20),
            by_map: BTreeMap::new(),
            served: (0, 0),
        }
    }
}

impl PathCache {
    /// The committed map of `domain`, if one is kept and current in `store`. One that is not
    /// is given up, with its searches.
    pub fn map(&mut self, domain: &Domain, store: &ChunkStore) -> Option<Arc<NavigationMap>> {
        let map = self.maps.get(domain)?;
        if map.is_current(store) {
            self.served.0 += 1;
            return Some(map.clone());
        }
        self.give_up(domain);
        None
    }

    /// Keeps `map`, just built from the committed terrain, as `domain`'s. Maps an open ledger
    /// holds are pinned; if only they could make room, it is not kept.
    pub fn keep(&mut self, domain: Domain, map: &Arc<NavigationMap>) {
        self.give_up(&domain);
        let pinned = |kept: &Arc<NavigationMap>| Arc::strong_count(kept) > 1;
        let bytes = map.logical_bytes();
        let given_up = self.maps.insert(domain, map.clone(), bytes, pinned);
        for (domain, _) in given_up.unwrap_or_default() {
            self.forget(&domain);
        }
    }

    fn give_up(&mut self, domain: &Domain) {
        self.maps.remove(domain);
        self.forget(domain);
    }

    /// Forgets the searches made on `domain`'s map.
    fn forget(&mut self, domain: &Domain) {
        for search in self.by_map.remove(domain).unwrap_or_default() {
            self.searches.remove(&search);
        }
    }

    /// The search `search` made on a kept map, if remembered.
    pub fn searched(&mut self, search: &Search) -> Option<Searched> {
        let searched = self.searches.get(search)?.clone();
        self.served.1 += 1;
        Some(searched)
    }

    /// Remembers `searched`, a complete search on the kept map of its domain; one past
    /// [`ROUTE_POSITIONS`], or on a map not kept, is not remembered.
    pub fn remember(&mut self, search: Search, searched: Searched) {
        let positions = searched.0.as_ref().map_or(0, Vec::len);
        let kept = self.maps.get(&search.0).is_some() && self.searches.get(&search).is_none();
        if positions > ROUTE_POSITIONS || !kept {
            return;
        }
        let made = self.by_map.entry(search.0).or_default();
        if made.len() == SEARCHES_PER_MAP {
            let oldest = made.pop_front().expect("a full map's searches");
            self.searches.remove(&oldest);
        }
        let bytes = SEARCH_BYTES + positions * size_of::<IVec3>();
        let given_up = self.searches.insert(search, searched, bytes, |_| false);
        let given_up = given_up.expect("no search is pinned, and every one fits the cap");
        self.by_map.entry(search.0).or_default().push_back(search);
        // The searches given up are the oldest of all, so each the oldest made on its map.
        for (oldest, _) in given_up {
            let made = self
                .by_map
                .get_mut(&oldest.0)
                .expect("a remembered search's map");
            assert_eq!(made.pop_front(), Some(oldest));
            if made.is_empty() {
                self.by_map.remove(&oldest.0);
            }
        }
    }

    /// Inspect retained maps by their exact half-open domain for performance accounting.
    pub fn maps(&self) -> impl Iterator<Item = (&[[i32; 3]; 2], &NavigationMap)> {
        self.maps.entries().map(|(key, map)| (key, map.as_ref()))
    }

    /// The maps and searches kept.
    #[doc(hidden)]
    pub fn kept(&self) -> (usize, usize) {
        (self.maps.len(), self.searches.len())
    }

    /// The maps served and the searches answered since the cache was made.
    #[doc(hidden)]
    pub fn served(&self) -> (u64, u64) {
        self.served
    }
}
