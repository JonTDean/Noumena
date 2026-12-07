//! Checked, contiguous, little-endian wire formats. See wit/api/WIRE.md.
mod commands;
pub use commands::*;
mod query;
mod records;
pub use query::*;
pub const MAX_DIAGNOSTIC_BYTES: usize = 1024;
pub const MAX_RECORDS: usize = 4096;
pub const MAX_CALL_BYTES: usize = 4 << 20;
pub const MAX_COMMANDS: usize = 131_072;
pub const MAX_STATE_BYTES: usize = 1 << 20;
pub const MAX_PATHS: usize = 64;
pub const MAX_PATH_NODES: usize = 2048;
pub const MAX_PATH_STEPS: usize = 256;
pub(crate) use records::{Reader, append};

pub const MAX_HOST_CALLS: usize = 256;
pub const MAX_INVOCATION_BYTES: usize = 16 << 20;
pub const MAX_ENTITIES: usize = 1_000_000;
pub const MAX_PACKAGE_COMPONENT_BYTES: usize = 64 << 20;
pub const MAX_SESSION_COMPONENT_BYTES: usize = 256 << 20;
pub const MAX_TICK_EVENT_BYTES: usize = 4 << 20;
pub const MAX_FOOTPRINT_CHUNKS: usize = 4096;
pub const MAX_TICK_FOOTPRINT_CHUNKS: usize = 32768;
