pub(super) mod catalog;
pub(super) mod delivery;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};
use serde::{Deserialize, Serialize};

pub const LIFE_PAGE_SIZE: usize = 128;
/// At most one plant per tile and u16::MAX animals per chunk.
pub const MAX_SLICE_LIFE: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize + u16::MAX as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeKind {
    MeadowGrass { biomass: u16 },
    MeadowGrazer { resting: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inhabitant {
    pub id: u64,
    /// Row-major tile within the absolute level.
    pub tile: u16,
    pub kind: LifeKind,
}

/// Contiguous pages from one immutable replacement. Serial increases per snapshot until reset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EcologyPage {
    pub coord: ChunkCoord,
    pub level: i32,
    pub serial: u64,
    pub offset: u32,
    pub last: bool,
    pub occupants: Vec<Inhabitant>,
}
