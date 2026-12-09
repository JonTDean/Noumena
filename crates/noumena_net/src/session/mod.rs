//! Per-client spatial interest bounds, canonical visible-state hashing, and faction ownership.

pub mod interest;
pub mod ownership;

pub use interest::{ViewBounds, peek_event_pos, peek_record_pos, visible_state_hash};
pub use ownership::FactionOwnership;
