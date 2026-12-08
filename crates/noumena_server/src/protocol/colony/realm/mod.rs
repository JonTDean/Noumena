//! Server-side realm protocol projection & command injection (v0.7 worlds, v0.8 factions).

pub mod worlds;
pub use worlds::{WorldsSnapshot, inject_world_command, project_worlds, snapshot_multi_world_meta};
