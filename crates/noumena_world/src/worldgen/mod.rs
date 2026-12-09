//! World generation: deterministic noise, the continent map, and the tiles of any chunk as a pure
//! function of the seed, config, continent and coordinate.

mod column;
mod continent;
pub mod noise;
mod strata;
pub mod words;

use std::fmt;

use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;
use xxhash_rust::xxh3::xxh3_64_with_seed;

pub use continent::{BORDER_CELLS, Biome, CELL_TILES, CellSample, ContinentMap};
pub use strata::generate_chunk;
pub use words::{
    LEXICON, MAX_WORLD_WORDS, MIN_WORLD_WORDS, WordCategory, WordEntry, WordError, WordWorldSpec,
    WorldTraits, lookup_word, world_from_words,
};

use crate::config::{ConfigError, WorldConfig};
use crate::tile::{
    LiquidKind, MaterialIndex, MaterialRegistry, RegistryError, Shape, Tile, base_materials,
};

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

#[derive(Clone, Debug)]
struct BaseMats {
    air: MaterialIndex,
    granite: MaterialIndex,
    basalt: MaterialIndex,
    limestone: MaterialIndex,
    sandstone: MaterialIndex,
    soil: MaterialIndex,
    clay: MaterialIndex,
    sand: MaterialIndex,
    grass: MaterialIndex,
    snow: MaterialIndex,
    gravel: MaterialIndex,
    /// Coal, iron and copper ore, with the levels each appears in.
    ores: [(MaterialIndex, i32, i32); 3],
}

impl BaseMats {
    fn lookup(registry: &MaterialRegistry) -> Result<BaseMats, GenError> {
        let get = |name: &str| {
            let id = format!("noumena.base:{name}");
            registry
                .index_of(&id)
                .ok_or(GenError::Registry(RegistryError::Unknown(id)))
        };
        Ok(BaseMats {
            air: get("air")?,
            granite: get("granite")?,
            basalt: get("basalt")?,
            limestone: get("limestone")?,
            sandstone: get("sandstone")?,
            soil: get("soil")?,
            clay: get("clay")?,
            sand: get("sand")?,
            grass: get("grass")?,
            snow: get("snow")?,
            gravel: get("gravel")?,
            ores: [
                (get("coal_ore")?, 20, 36),
                (get("iron_ore")?, 8, 28),
                (get("copper_ore")?, 4, 20),
            ],
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct Seeds {
    surface: u64,
    strata: [u64; 3],
    cave: u64,
    aquifer: u64,
    ores: [u64; 3],
}

impl Seeds {
    fn new(seed: u64) -> Seeds {
        let s = |label: &str| sub_seed(seed, label);
        Seeds {
            surface: s("surface"),
            strata: [s("strata-deep"), s("strata-middle"), s("strata-kind")],
            cave: s("cave"),
            aquifer: s("aquifer"),
            ores: [s("ore-coal"), s("ore-iron"), s("ore-copper")],
        }
    }
}

/// Everything chunk generation reads. Built once per world; generation never mutates it.
#[derive(Resource, Clone)]
pub struct WorldGen {
    pub seed: u64,
    pub config: WorldConfig,
    pub continent: ContinentMap,
    pub traits: WorldTraits,
    mats: BaseMats,
    seeds: Seeds,
}

impl WorldGen {
    /// Creates a new world's generator: registers the base materials and generates the continent.
    pub fn new(
        seed: u64,
        config: WorldConfig,
        registry: &mut MaterialRegistry,
    ) -> Result<WorldGen, GenError> {
        Self::new_with_traits(seed, config, WorldTraits::default(), registry)
    }

    /// Creates a new world's generator shaped by word-derived [`WorldTraits`].
    pub fn new_with_traits(
        seed: u64,
        config: WorldConfig,
        traits: WorldTraits,
        registry: &mut MaterialRegistry,
    ) -> Result<WorldGen, GenError> {
        config.validate().map_err(GenError::Config)?;
        for def in base_materials() {
            registry.register(def).map_err(GenError::Registry)?;
        }
        let continent = ContinentMap::generate_with_traits(seed, &config, traits);
        let mut world_gen = WorldGen::from_parts(seed, config, continent, registry)?;
        world_gen.traits = traits;
        Ok(world_gen)
    }

    /// Rebuilds a saved world's generator from its parts.
    pub fn from_parts(
        seed: u64,
        config: WorldConfig,
        continent: ContinentMap,
        registry: &MaterialRegistry,
    ) -> Result<WorldGen, GenError> {
        config.validate().map_err(GenError::Config)?;
        let fits = continent.cells_x.checked_mul(continent.cell) == Some(config.width)
            && continent.cells_y.checked_mul(continent.cell) == Some(config.depth);
        if !fits {
            return Err(GenError::ContinentData(
                "continent map doesn't match the world size",
            ));
        }
        let mats = BaseMats::lookup(registry)?;
        Ok(WorldGen {
            seed,
            config,
            continent,
            traits: WorldTraits::default(),
            mats,
            seeds: Seeds::new(seed),
        })
    }

    /// The level of the ground's `Floor` tile in a column.
    #[must_use]
    pub fn surface_level(&self, x: i32, y: i32) -> i32 {
        column::column(self, x, y).ground
    }

    #[must_use]
    pub fn in_world(&self, pos: IVec3) -> bool {
        let c = &self.config;
        pos.cmpge(IVec3::ZERO).all()
            && pos.x < c.width as i32
            && pos.y < c.depth as i32
            && pos.z < c.levels as i32
    }

    /// The tile at a position outside the world: rock below it, the endless ocean around it up to sea
    /// level, and air above.
    #[must_use]
    pub fn outside_tile(&self, pos: IVec3) -> Tile {
        let air = Tile::new(self.mats.air, Shape::Open);
        match pos.z {
            z if z < 0 => Tile::new(self.mats.basalt, Shape::Solid),
            z if z < self.config.sea_level as i32 => air.with_liquid(LiquidKind::Water, 7),
            _ => air,
        }
    }

    /// Whether a position belongs to the ocean ring's endless reservoir: the ring's water (below sea
    /// level), and everything outside the world.
    #[must_use]
    pub fn is_ocean_reservoir(&self, pos: IVec3) -> bool {
        let sea = self.config.sea_level as i32;
        !self.in_world(pos) || (column::in_ring(&self.config, pos.x, pos.y) && pos.z < sea)
    }
}
