//! Noumena simulation primitives: the tick counter, seeds, deterministic random streams
//! and state hashing. Everything here is deterministic: the same seed and inputs always
//! produce the same values on the same build.

mod hash;
mod rng;
mod tick;

pub use hash::{StateHash, StateHasher};
pub use rng::{RngStreams, SimRng};
pub use tick::{DEFAULT_TICKS_PER_SECOND, SimSeed, SimTick};
