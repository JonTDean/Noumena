//! Server-side realm protocol projection & command injection (v0.8 worlds, v0.9 factions).

pub mod factions;
pub mod worlds;
pub use factions::{
    FactionsSnapshot, inject_faction_command, project_factions, snapshot_faction_meta,
};
pub use worlds::{WorldsSnapshot, inject_world_command, project_worlds, snapshot_multi_world_meta};
