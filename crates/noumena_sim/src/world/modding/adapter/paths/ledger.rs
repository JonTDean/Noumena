//! The maps one system's invocation paths over: a logical ledger, the same whatever any cache
//! holds. A domain's map is admitted once for each terrain generation of the open transaction,
//! charged the domain's volume in tile credits against the system's and the session's caps
//! before it is built, and held, the oldest given up first, within the invocation's working set.
use bevy_ecs::prelude::Resource;
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use noumena_navigation::{MapError, NavigationMap};
use std::collections::BTreeMap;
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
    admitted: u64,
    generation: usize,
    map: NavigationMap,
}

/// The maps one invocation holds, by domain and in the order they were admitted, and the tile
/// credits its system has spent.
#[derive(Default)]
pub(crate) struct Maps {
    held: BTreeMap<Domain, Held>,
    order: BTreeMap<u64, Domain>,
    admitted: u64,
    bytes: usize,
    spent: u64,
}

impl Maps {
    /// Whether the map of `domain` at the terrain `generation` is held.
    pub fn holds(&self, domain: &Domain, generation: usize) -> bool {
        (self.held.get(domain)).is_some_and(|held| held.generation == generation)
    }

    fn give_up(&mut self, domain: &Domain) {
        if let Some(held) = self.held.remove(domain) {
            self.order.remove(&held.admitted);
            self.bytes -= held.map.logical_bytes();
        }
    }

    /// The map of `domain` at the transaction's terrain `generation`: the one held, or else one
    /// `build` makes within the map cap, once `volume` tile credits are charged to the system
    /// and to the `session`'s count.
    pub fn admit(
        &mut self,
        (domain, volume, generation): (Domain, u64, usize),
        caps: PathCaps,
        session: &AtomicU64,
        build: impl FnOnce(usize) -> Result<NavigationMap, MapError>,
    ) -> HostResult<&NavigationMap> {
        if !self.holds(&domain, generation) {
            self.give_up(&domain);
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
            let bytes = map.logical_bytes();
            if bytes > caps.working_set {
                return Err(HostError::new(FaultCode::Limit, "path working set"));
            }
            while self.bytes + bytes > caps.working_set {
                let oldest = *self.order.values().next().expect("held maps fill the set");
                self.give_up(&oldest);
            }
            let admitted = self.admitted;
            (self.admitted, self.bytes) = (admitted + 1, self.bytes + bytes);
            self.order.insert(admitted, domain);
            let held = Held {
                admitted,
                generation,
                map,
            };
            self.held.insert(domain, held);
        }
        Ok(&self.held[&domain].map)
    }
}
