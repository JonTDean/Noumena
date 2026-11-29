//! Noumena's liquids: water as staged, volume-conserving transfers over the chunks whose liquids may
//! still move, each tick planned from a snapshot of the tiles. Depends only on non-rendering Bevy
//! crates.

mod plan;

pub use plan::{MAX_DEPTH, Transfer, plan};
