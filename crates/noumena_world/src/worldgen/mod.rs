//! World generation: deterministic noise, the continent map, and the generator that the chunk
//! generator reads: each column's ground level and the ocean reservoir.

mod column;
mod continent;
pub mod noise;

use std::fmt;

use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;
use xxhash_rust::xxh3::xxh3_64_with_seed;

pub use continent::{BORDER_CELLS, Biome, CELL_TILES, CellSample, ContinentMap};

use crate::config::{ConfigError, WorldConfig};
use crate::tile::{MaterialRegistry, RegistryError, base_materials};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenError {
    Config(ConfigError),
    Registry(RegistryError),
    /// A saved continent map is damaged, from an unknown version, or doesn't fit the world.
    ContinentData(&'static str),
}

impl fmt::Display for GenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(e) => write!(f, "invalid world config: {e}"),
            Self::Registry(e) => write!(f, "world materials: {e}"),
            Self::ContinentData(why) => write!(f, "invalid continent map: {why}"),
        }
    }
}

impl std::error::Error for GenError {}

/// A seed for one generation layer, derived from the world seed and the layer's name.
pub(crate) fn sub_seed(seed: u64, label: &str) -> u64 {
    xxh3_64_with_seed(label.as_bytes(), seed)
}

#[derive(Clone, Copy, Debug)]
struct Seeds {
    surface: u64,
}

impl Seeds {
    fn new(seed: u64) -> Seeds {
        let s = |label: &str| sub_seed(seed, label);
        Seeds {
            surface: s("surface"),
        }
    }
}

/// Everything chunk generation reads. Built once per world; generation never mutates it.
#[derive(Resource, Clone)]
pub struct WorldGen {
    pub seed: u64,
    pub config: WorldConfig,
    pub continent: ContinentMap,
    seeds: Seeds,
}

impl WorldGen {
    /// Creates a new world's generator: registers the base materials and generates the continent.
    pub fn new(
        seed: u64,
        config: WorldConfig,
        registry: &mut MaterialRegistry,
    ) -> Result<WorldGen, GenError> {
        config.validate().map_err(GenError::Config)?;
        for def in base_materials() {
            registry.register(def).map_err(GenError::Registry)?;
        }
        let continent = ContinentMap::generate(seed, &config);
        let seeds = Seeds::new(seed);
        Ok(WorldGen {
            seed,
            config,
            continent,
            seeds,
        })
    }

    /// The level of the ground's `Floor` tile in a column.
    #[must_use]
    pub fn surface_level(&self, x: i32, y: i32) -> i32 {
        column::ground(self, x, y)
    }

    #[must_use]
    pub fn in_world(&self, pos: IVec3) -> bool {
        let c = &self.config;
        pos.cmpge(IVec3::ZERO).all()
            && pos.x < c.width as i32
            && pos.y < c.depth as i32
            && pos.z < c.levels as i32
    }

    /// Whether a position belongs to the ocean ring's endless reservoir: the ring's water (below sea
    /// level), and everything outside the world.
    #[must_use]
    pub fn is_ocean_reservoir(&self, pos: IVec3) -> bool {
        let sea = self.config.sea_level as i32;
        !self.in_world(pos) || (column::in_ring(&self.config, pos.x, pos.y) && pos.z < sea)
    }
}
