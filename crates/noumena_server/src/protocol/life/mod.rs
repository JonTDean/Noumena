pub(super) mod catalog;
pub(super) mod delivery;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};
use serde::{Deserialize, Serialize};

pub const LIFE_PAGE_SIZE: usize = 128;
/// 47 bytes of maximum-width Postcard framing and 26 bytes per public record.
pub const MAX_LIFE_PAGE_BYTES: usize = 47 + LIFE_PAGE_SIZE * 26;
/// At most one plant per tile and u16::MAX animals per chunk.
pub const MAX_SLICE_LIFE: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize + u16::MAX as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeState {
    Plant { biomass: u16 },
    Animal { resting: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inhabitant {
    pub id: u64,
    /// Row-major tile within the absolute level.
    pub tile: u16,
    /// Stable-name ranks in the matching public package catalog.
    pub species: u32,
    pub appearance: u32,
    pub kind: LifeState,
}

/// Contiguous pages from one immutable replacement. Serial increases per snapshot until reset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EcologyPage {
    pub coord: ChunkCoord,
    pub level: i32,
    pub serial: u64,
    /// Completed tick at which this immutable replacement was captured.
    pub tick: u64,
    pub offset: u32,
    pub last: bool,
    pub occupants: Vec<Inhabitant>,
}
