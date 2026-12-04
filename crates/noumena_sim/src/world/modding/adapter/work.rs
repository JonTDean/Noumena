//! What a committed plan grants its tick's mod systems: each system's terrain footprint; spatial
//! work, counted against the design's caps per call, per system and per session; and the caps
//! on paths, and the session's path domain tiles.
use super::{Footprints, PathCaps};
use bevy_ecs::prelude::Resource;
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Spatial bucket and candidate visits allowed per call, per system invocation and per session
/// in a tick. A hook for tests to reach the caps: every peer runs the default, the design's
/// caps, as it runs every other limit, so they are neither hashed nor saved. A tick holds the
/// caps read as its plan is committed, and initialization those read as packages install.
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
}
