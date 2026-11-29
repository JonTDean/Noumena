//! World dimensions and chunk coordinates.

use std::cmp::Ordering;
use std::fmt;

use bevy_math::IVec3;
use serde::{Deserialize, Serialize};

/// Chunk width and depth in tiles.
pub const CHUNK_SIZE_XY: i32 = 32;
/// Chunk height in levels.
pub const CHUNK_SIZE_Z: i32 = 16;
/// Tiles in one chunk.
pub const CHUNK_TILES: usize = 16_384;

/// The size and layout of one world. Levels are a configuration value, not a constant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldConfig {
    pub width: u32,
    pub depth: u32,
    pub levels: u32,
    pub surface_level: u32,
    pub sea_level: u32,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            width: 4096,
            depth: 4096,
            levels: 64,
            surface_level: 40,
            sea_level: 40,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// Coordinate values and the continent's cell count must fit their integer types.
    DimensionsTooLarge,
    /// Width and depth must be positive multiples of the chunk width.
    Footprint { width: u32, depth: u32 },
    /// Levels must be a positive multiple of the chunk height.
    Levels(u32),
    /// Surface and sea level must lie inside the world's levels.
    LevelOutOfRange { name: &'static str, value: u32 },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionsTooLarge => {
                f.write_str("world dimensions exceed the coordinate or continent index range")
            }
            Self::Footprint { width, depth } => {
                write!(
                    f,
                    "world footprint {width}x{depth} must be positive multiples of 32"
                )
            }
            Self::Levels(levels) => write!(f, "{levels} levels must be a positive multiple of 16"),
            Self::LevelOutOfRange { name, value } => {
                write!(f, "{name} {value} is outside the world")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl WorldConfig {
    /// The default footprint with `levels` levels, keeping the surface and sea at the same share of
    /// the height (40 of 64).
    #[must_use]
    pub fn with_levels(levels: u32) -> WorldConfig {
        let surface = (u64::from(levels) * 5 / 8) as u32;
        WorldConfig {
            levels,
            surface_level: surface,
            sea_level: surface,
            ..WorldConfig::default()
        }
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        let xy = CHUNK_SIZE_XY as u32;
        if self.width == 0
            || self.depth == 0
            || !self.width.is_multiple_of(xy)
            || !self.depth.is_multiple_of(xy)
        {
            return Err(ConfigError::Footprint {
                width: self.width,
                depth: self.depth,
            });
        }
        if self.levels == 0 || !self.levels.is_multiple_of(CHUNK_SIZE_Z as u32) {
            return Err(ConfigError::Levels(self.levels));
        }
        let cell = crate::worldgen::CELL_TILES;
        if [self.width, self.depth, self.levels]
            .iter()
            .any(|&n| n > i32::MAX as u32)
            || (self.width / cell).checked_mul(self.depth / cell).is_none()
        {
            return Err(ConfigError::DimensionsTooLarge);
        }
        for (name, value) in [
            ("surface level", self.surface_level),
            ("sea level", self.sea_level),
        ] {
            if value >= self.levels {
                return Err(ConfigError::LevelOutOfRange { name, value });
            }
        }
        Ok(())
    }

    /// The world's size in chunks.
    #[must_use]
    pub fn chunk_extent(&self) -> IVec3 {
        IVec3::new(
            (self.width / CHUNK_SIZE_XY as u32) as i32,
            (self.depth / CHUNK_SIZE_XY as u32) as i32,
            (self.levels / CHUNK_SIZE_Z as u32) as i32,
        )
    }
}

/// A chunk's position in chunk units. Ordered by (z, y, x).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkCoord(pub IVec3);

impl Ord for ChunkCoord {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.0.z, self.0.y, self.0.x).cmp(&(other.0.z, other.0.y, other.0.x))
    }
}

impl PartialOrd for ChunkCoord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const SIZE: IVec3 = IVec3::new(CHUNK_SIZE_XY, CHUNK_SIZE_XY, CHUNK_SIZE_Z);

impl ChunkCoord {
    /// The chunk containing `tile`, using floor division so negative tiles work.
    #[must_use]
    pub fn of(tile: IVec3) -> ChunkCoord {
        ChunkCoord(tile.div_euclid(SIZE))
    }

    /// The world position of the chunk's (0, 0, 0) tile.
    #[must_use]
    pub fn origin(self) -> IVec3 {
        self.0 * SIZE
    }

    /// The index of `tile` inside its chunk: `z * 1024 + y * 32 + x` on local coordinates.
    #[must_use]
    pub fn local_index(tile: IVec3) -> usize {
        let local = tile.rem_euclid(SIZE);
        ((local.z * CHUNK_SIZE_XY + local.y) * CHUNK_SIZE_XY + local.x) as usize
    }

    /// The local coordinates of a tile index.
    #[must_use]
    pub fn local_tile(self, index: usize) -> IVec3 {
        let index = index as i32;
        let x = index % CHUNK_SIZE_XY;
        let y = (index / CHUNK_SIZE_XY) % CHUNK_SIZE_XY;
        let z = index / (CHUNK_SIZE_XY * CHUNK_SIZE_XY);
        IVec3::new(x, y, z)
    }
}
