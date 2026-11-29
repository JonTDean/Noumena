//! World generation: deterministic noise, the continent map, and (from the chunk generator) the
//! tiles of any chunk as a pure function of the seed, config, continent and coordinate.

mod continent;
pub mod noise;

use std::fmt;

pub use continent::{BORDER_CELLS, Biome, CELL_TILES, CellSample, ContinentMap};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenError {
    /// A saved continent map is damaged or from an unknown version.
    ContinentData(&'static str),
}

impl fmt::Display for GenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContinentData(why) => write!(f, "invalid continent map: {why}"),
        }
    }
}

impl std::error::Error for GenError {}
