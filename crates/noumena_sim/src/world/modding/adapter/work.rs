//! What a committed plan grants its tick's mod systems: each system's terrain footprint; spatial
//! work, counted against the design's caps per call, per system and per session; and the caps
//! on paths, and the session's path domain tiles.
pub(super) use super::lease::probe::Measurement;
pub use super::lease::probe::{ModProbe, ModWork};
use super::{Footprints, PathCaps};
use bevy_ecs::prelude::{Resource, World};
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Spatial bucket and candidate visits allowed per call, per system invocation and per session
/// in a tick. A hook for tests to reach the caps: every peer runs the default, the design's
/// caps, as it runs every other limit, so they are neither hashed nor saved, and a cap set past
/// the design's is held to it, so the hook can only tighten. A tick holds the caps read as its
/// plan is committed, and initialization those read as packages install.
#[doc(hidden)]
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpatialCaps {
    pub call: u64,
    pub system: u64,
    pub session: u64,
}

impl Default for SpatialCaps {
    fn default() -> Self {
        Self {
            call: 1 << 20,
            system: 1 << 28,
            session: 1 << 29,
        }
    }
}

impl SpatialCaps {
    /// These caps, each held to the design's.
    fn within_design(self) -> Self {
        let design = Self::default();
        Self {
            call: self.call.min(design.call),
            system: self.system.min(design.system),
            session: self.session.min(design.session),
        }
    }
}

/// A pass's grant: each admitted system's footprint, only as a planned tick runs; the caps on
/// spatial work, and the session's so far in the tick; and the caps on paths, and the session's
/// path domain tiles so far.
#[derive(Debug, Default)]
pub struct Grant {
    pub footprints: Option<Footprints>,
    pub caps: SpatialCaps,
    pub session: AtomicU64,
    pub paths: PathCaps,
    pub tiles: AtomicU64,
}

impl Grant {
    /// A pass's grant of `footprints`, under the world's caps on spatial work and on paths: the
    /// design's, or tighter where a test sets them.
    pub fn of(world: &World, footprints: Option<Footprints>) -> Self {
        let caps = world.get_resource().copied().unwrap_or_default();
        let paths = world.get_resource().copied().unwrap_or_default();
        Self {
            footprints,
            caps: SpatialCaps::within_design(caps),
            paths: PathCaps::within_design(paths),
            ..Self::default()
        }
    }
}

/// Charges the spatial visits of one call to the call, its system and the session.
pub(super) struct Ledger<'a> {
    caps: SpatialCaps,
    call: u64,
    system: &'a AtomicU64,
    session: &'a AtomicU64,
}

impl<'a> Ledger<'a> {
    pub fn new(caps: SpatialCaps, system: &'a AtomicU64, session: &'a AtomicU64) -> Self {
        let call = 0;
        Self {
            caps,
            call,
            system,
            session,
        }
    }

    /// Charges `visits` about to be made, refusing them past any cap. Refused visits are never
    /// made, so they are not counted. One thread charges, so loading and storing serve.
    pub fn charge(&mut self, visits: u64) -> HostResult<()> {
        let after = |spent: u64| spent.saturating_add(visits);
        let call = after(self.call);
        let system = after(self.system.load(Relaxed));
        let session = after(self.session.load(Relaxed));
        let caps = self.caps;
        if call > caps.call || system > caps.system || session > caps.session {
            return Err(HostError::new(FaultCode::Limit, "spatial work"));
        }
        self.call = call;
        self.system.store(system, Relaxed);
        self.session.store(session, Relaxed);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_is_refused_past_the_call_the_system_or_the_session_cap() {
        let caps = SpatialCaps {
            call: 4,
            system: 6,
            session: 9,
        };
        let refused = |charged: HostResult<()>| charged.is_err_and(|e| e.code == FaultCode::Limit);
        let (first, second, session) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
        let spent = || {
            (
                first.load(Relaxed),
                second.load(Relaxed),
                session.load(Relaxed),
            )
        };
        // A call may spend up to its cap, and no more; what it is refused is not spent.
        let mut call = Ledger::new(caps, &first, &session);
        assert!(call.charge(3).is_ok() && call.charge(1).is_ok());
        assert!(refused(call.charge(1)));
        assert_eq!(spent(), (4, 0, 4));
        // Its system has spent 4 of 6 across calls.
        let mut call = Ledger::new(caps, &first, &session);
        assert!(call.charge(2).is_ok());
        assert!(refused(call.charge(1)), "the system's cap");
        // Another system draws on the session, 8 spent of 9.
        let mut call = Ledger::new(caps, &second, &session);
        assert!(call.charge(2).is_ok());
        assert!(refused(call.charge(2)), "the session's cap");
        assert!(call.charge(1).is_ok());
        assert_eq!(spent(), (6, 3, 9));
    }

    #[test]
    fn a_grant_holds_each_cap_a_test_sets_to_the_designs_at_most() {
        let mut world = World::new();
        let design = (SpatialCaps::default(), PathCaps::default());
        let grant = Grant::of(&world, None);
        assert_eq!((grant.caps, grant.paths), design);
        let wide = u64::MAX;
        world.insert_resource(SpatialCaps {
            call: wide,
            system: 1,
            session: wide,
        });
        world.insert_resource(PathCaps {
            system: wide,
            session: 2,
            map: usize::MAX,
            working_set: 3,
        });
        let grant = Grant::of(&world, None);
        let caps = SpatialCaps {
            system: 1,
            ..design.0
        };
        let paths = PathCaps {
            session: 2,
            working_set: 3,
            ..design.1
        };
        assert_eq!((grant.caps, grant.paths), (caps, paths));
    }
}
