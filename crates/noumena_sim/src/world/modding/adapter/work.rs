//! What a committed plan grants its tick's mod systems: each system's terrain footprint, and
//! spatial work, counted against the design's caps per call, per system and per session.
use super::Footprints;
use bevy_ecs::prelude::Resource;
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Spatial bucket and candidate visits allowed per call, per system invocation and per session
/// in a tick. The default holds the design's caps; read as each pass is leased.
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

/// A pass's grant: each admitted system's footprint, only as a planned tick runs, and the
/// session's spatial work so far in the tick.
#[derive(Debug, Default)]
pub struct Grant {
    pub footprints: Option<Footprints>,
    pub session: AtomicU64,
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

    /// Charges `visits` about to be made, refusing them past any cap.
    pub fn charge(&mut self, visits: u64) -> HostResult<()> {
        self.call = self.call.saturating_add(visits);
        let system = self
            .system
            .fetch_add(visits, Relaxed)
            .saturating_add(visits);
        let session = self
            .session
            .fetch_add(visits, Relaxed)
            .saturating_add(visits);
        let caps = self.caps;
        match self.call <= caps.call && system <= caps.system && session <= caps.session {
            true => Ok(()),
            false => Err(HostError::new(FaultCode::Limit, "spatial work")),
        }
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
        // A call may spend up to its cap, and no more.
        let mut call = Ledger::new(caps, &first, &session);
        assert!(call.charge(3).is_ok() && call.charge(1).is_ok());
        assert!(refused(call.charge(1)));
        // Its system has spent 5 of 6 across calls.
        let mut call = Ledger::new(caps, &first, &session);
        assert!(call.charge(1).is_ok());
        assert!(refused(call.charge(1)), "the system's cap");
        // Another system draws on the session, 7 spent of 9.
        let mut call = Ledger::new(caps, &second, &session);
        assert!(call.charge(2).is_ok());
        assert!(refused(call.charge(1)), "the session's cap");
    }
}
