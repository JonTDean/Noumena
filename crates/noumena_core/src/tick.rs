//! The simulation tick counter and world seed.

use bevy_ecs::prelude::Resource;

/// Simulation ticks per in-game second at 1× speed. Provisional: v0.1 confirms the base
/// tick rate.
pub const DEFAULT_TICKS_PER_SECOND: u32 = 60;

/// The number of simulation ticks run so far.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimTick(pub u64);

impl SimTick {
    /// Next completed tick, or None once all representable ticks have run.
    #[must_use]
    pub fn checked_next(self) -> Option<SimTick> {
        self.0.checked_add(1).map(SimTick)
    }

    /// The tick count as a plain number.
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}

/// The seed every random stream in a world derives from.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimSeed(pub u64);
