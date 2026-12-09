//! Noumena's world: tiles, materials, chunks and their storage forms, on-demand generation and the
//! active set. Depends only on non-rendering Bevy crates, so the server and client share it.

mod chunk;
mod config;
mod loading;
mod save_glue;
mod tile;
mod worldgen;

pub use chunk::{
    Chunk, ChunkEntry, ChunkStore, CodecError, LifecyclePolicy, SavedChunk, active_set, codec,
    world_hash,
};
pub use config::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, CHUNK_TILES, ChunkCoord, ConfigError, WorldConfig};
pub use loading::{
    DEFAULT_ZOOM, PIXELS_PER_TILE, REFERENCE_VIEWPORT, VIEW_LEVELS_BELOW, default_view_anchor,
    from_save_indexed, from_save_indexed_with_progress, saved_view_chunks, view_region,
};
pub use save_glue::{
    LoadError, LoadedWorld, from_save, from_save_with_progress, save_order, to_save,
};
pub use tile::{
    FLAG_REVEALED, LiquidKind, MaterialDef, MaterialIndex, MaterialRegistry, RegistryError, Shape,
    Tile, TileError, base_materials,
};
pub use worldgen::{
    BORDER_CELLS, Biome, CELL_TILES, CellSample, ContinentMap, GenError, LEXICON, MAX_WORLD_WORDS,
    MIN_WORLD_WORDS, WordCategory, WordEntry, WordError, WordWorldSpec, WorldGen, WorldTraits,
    generate_chunk, lookup_word, noise, world_from_words,
};
