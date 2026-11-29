//! Noumena's world: tiles, materials, chunks and their storage forms, on-demand generation and the
//! active set. Depends only on non-rendering Bevy crates, so the server and client share it.

mod chunk;
mod config;
mod tile;
mod worldgen;

pub use chunk::{
    Chunk, ChunkEntry, ChunkStore, CodecError, LifecyclePolicy, active_set, codec, world_hash,
};
pub use config::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, CHUNK_TILES, ChunkCoord, ConfigError, WorldConfig};
pub use tile::{
    FLAG_REVEALED, LiquidKind, MaterialDef, MaterialIndex, MaterialRegistry, RegistryError, Shape,
    Tile, TileError, base_materials,
};
pub use worldgen::{
    BORDER_CELLS, Biome, CELL_TILES, CellSample, ContinentMap, GenError, WorldGen, generate_chunk,
    noise,
};
