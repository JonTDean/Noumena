//! World generation: deterministic noise, the continent map, and (from the chunk generator) the
//! tiles of any chunk as a pure function of the seed, config, continent and coordinate.

mod continent;
pub mod noise;

pub use continent::{BORDER_CELLS, Biome, CELL_TILES, CellSample, ContinentMap};
