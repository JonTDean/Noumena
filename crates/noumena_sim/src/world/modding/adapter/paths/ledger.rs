//! The maps one system's invocation paths over: a logical ledger, the same whatever any cache
//! holds. A domain's map is admitted once for each terrain generation of the open transaction,
//! charged the domain's volume in tile credits against the system's and the session's caps
//! before it is built, and held, the oldest given up first, within the invocation's working set.
use super::fifo::Fifo;
use bevy_ecs::prelude::Resource;
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use noumena_navigation::{MapError, NavigationMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Domain tile credits allowed one system's invocation and all systems in a tick; the bytes one
/// map may hold as it is built; and the bytes of the maps one invocation holds. A hook for
/// tests to reach the caps, as `SpatialCaps` is: every peer runs the default, the design's, and
/// a cap set past the design's is held to it.
#[doc(hidden)]
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathCaps {
    pub system: u64,
    pub session: u64,
    pub map: usize,
    pub working_set: usize,
}

impl Default for PathCaps {
    fn default() -> Self {
        Self {
            system: 1 << 25,
            session: 1 << 26,
            map: 64 << 20,
            working_set: 192 << 20,
        }
    }
}

impl PathCaps {
    /// These caps, each held to the design's.
    pub(crate) fn within_design(self) -> Self {
        let design = Self::default();
        Self {
            system: self.system.min(design.system),
            session: self.session.min(design.session),
            map: self.map.min(design.map),
            working_set: self.working_set.min(design.working_set),
        }
    }
}

/// A domain's exact half-open bounds, as `[min, max]` coordinates.
pub(super) type Domain = [[i32; 3]; 2];

struct Held {
    generation: usize,
    map: Arc<NavigationMap>,
    /// Whether the batch had written no tile of the domain.
    committed: bool,
}

/// The maps one invocation holds, by domain, in the order they were admitted; and the tile
/// credits its system has spent.
pub(crate) struct Maps {
    held: Fifo<Domain, Held>,
    spent: u64,
    peak_map: usize,
    peak_held: usize,
}

impl Maps {
    /// No maps, holding at most `working_set` bytes of them.
    pub fn new(working_set: usize) -> Self {
        Self {
            held: Fifo::new(usize::MAX, working_set),
            spent: 0,
            peak_map: 0,
            peak_held: 0,
        }
    }

    pub(crate) fn work(&self) -> (u64, usize, usize) {
        (self.spent, self.peak_map, self.peak_held)
    }

    /// Whether the map of `domain` at the terrain `generation` is held.
    pub fn holds(&self, domain: &Domain, generation: usize) -> bool {
        (self.held.get(domain)).is_some_and(|held| held.generation == generation)
    }

    /// The map of `domain` at the transaction's terrain `generation`, and whether the batch had
    /// written no tile of it: the one held, or else one `build` makes within the map cap, once
    /// `volume` tile credits are charged to the system and to the `session`'s count.
    pub fn admit(
        &mut self,
        (domain, volume, generation): (Domain, u64, usize),
        caps: PathCaps,
        session: &AtomicU64,
        build: impl FnOnce(usize) -> Result<(Arc<NavigationMap>, bool), MapError>,
    ) -> HostResult<(&NavigationMap, bool)> {
        if !self.holds(&domain, generation) {
            self.held.remove(&domain);
            let system = self.spent.saturating_add(volume);
            let all = session.load(Relaxed).saturating_add(volume);
            if system > caps.system || all > caps.session {
                return Err(HostError::new(FaultCode::Limit, "path domain tiles"));
            }
            self.spent = system;
            session.store(all, Relaxed);
            let map = build(caps.map).map_err(|error| match error {
                MapError::Memory => HostError::new(FaultCode::Limit, "navigation map memory"),
                error => HostError::new(FaultCode::Unavailable, error.to_string()),
            })?;
            let (map, committed) = map;
            self.peak_map = self.peak_map.max(map.peak_bytes());
            let held = Held {
                generation,
                map,
                committed,
            };
            let bytes = held.map.logical_bytes();
            if self.held.insert(domain, held, bytes, |_| false).is_none() {
                return Err(HostError::new(FaultCode::Limit, "path working set"));
            }
            self.peak_held = self.peak_held.max(self.held.bytes());
        }
        let held = self.held.get(&domain).expect("just held");
        Ok((held.map.as_ref(), held.committed))
    }
}
