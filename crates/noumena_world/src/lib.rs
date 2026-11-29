//! Noumena's world: tiles, materials, chunks and their storage forms, on-demand generation and the
//! active set. Depends only on non-rendering Bevy crates, so the server and client share it.

mod config;

pub use config::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, CHUNK_TILES, ChunkCoord, ConfigError, WorldConfig};
