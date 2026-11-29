//! Converting a world to and from the save format. A save holds what can't be regenerated: the
//! seed, config, material order and continent map, the modified chunks, and the chunks whose liquids
//! were still moving. Pristine chunks are regenerated from the seed instead of saved.

use std::fmt;

use bevy_math::IVec3;
use noumena_save::{SAVE_FORMAT_VERSION, SaveData, SaveError, SaveHeader, SaveReader};

use crate::chunk::{Chunk, ChunkStore, CodecError, codec};
use crate::config::{ChunkCoord, WorldConfig};
use crate::tile::{MaterialDef, MaterialRegistry};
use crate::worldgen::{ContinentMap, GenError, WorldGen};

/// A world read back from a save.
pub struct LoadedWorld {
    pub world_gen: WorldGen,
    pub registry: MaterialRegistry,
    pub store: ChunkStore,
    pub tick: u64,
    pub speed: u8,
    pub view: IVec3,
}

#[derive(Debug)]
pub enum LoadError {
    Save(SaveError),
    /// The save's world can't be rebuilt: a bad config, continent map or missing material.
    World(GenError),
    /// A saved chunk passed its checksum but doesn't decode.
    Chunk {
        coord: [i32; 3],
        error: CodecError,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(e) => e.fmt(f),
            Self::World(e) => write!(f, "the save's world can't be rebuilt: {e}"),
            Self::Chunk { coord, error } => write!(f, "saved chunk {coord:?} is damaged: {error}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<SaveError> for LoadError {
    fn from(e: SaveError) -> Self {
        Self::Save(e)
    }
}

/// Everything to save for this world at `tick`.
pub fn to_save(
    world_gen: &WorldGen,
    registry: &MaterialRegistry,
    store: &ChunkStore,
    tick: u64,
    speed: u8,
    view: IVec3,
) -> Result<SaveData, CodecError> {
    let c = &world_gen.config;
    let header = SaveHeader {
        format_version: SAVE_FORMAT_VERSION,
        game_version: env!("CARGO_PKG_VERSION").to_owned(),
        seed: world_gen.seed,
        config: [c.width, c.depth, c.levels, c.surface_level, c.sea_level],
        materials: registry.ids(),
        continent: world_gen.continent.to_bytes(),
        tick,
        speed,
        view: view.to_array(),
        awake: store.unsettled().iter().map(|c| c.0.to_array()).collect(),
    };
    let chunks = store
        .modified()
        .map(|(coord, chunk)| {
            let bytes = match chunk {
                Chunk::Compressed(bytes) => bytes.clone(),
                Chunk::Deferred(saved) => saved.bytes()?.to_vec(),
                other => codec::encode(&*other.to_tiles()?),
            };
            Ok((coord.0.to_array(), bytes))
        })
        .collect::<Result<Vec<_>, CodecError>>()?;
    Ok(SaveData { header, chunks })
}

/// `coords` ordered for loading: nearest the chunk holding `view` first (by the largest axis
/// distance), then in coordinate order.
#[must_use]
pub fn save_order(coords: &[[i32; 3]], view: IVec3) -> Vec<[i32; 3]> {
    let centre = ChunkCoord::of(view).0;
    let mut order = coords.to_vec();
    order.sort_by_key(|c| {
        let at = IVec3::from_array(*c);
        let distance = c
            .iter()
            .zip(centre.to_array())
            .map(|(&from, to)| from.abs_diff(to))
            .max();
        (distance, ChunkCoord(at))
    });
    order
}

/// Rebuilds a saved world: its generator and material order from the header, then its chunks, the
/// view's first. `defs` must define every material the save names, in any order.
pub fn from_save(reader: &mut SaveReader, defs: &[MaterialDef]) -> Result<LoadedWorld, LoadError> {
    from_save_with_progress(reader, defs, |_, _| {})
}

/// Rebuilds a save and reports the number of checked chunks out of the total.
pub fn from_save_with_progress(
    reader: &mut SaveReader,
    defs: &[MaterialDef],
    mut progress: impl FnMut(u32, u32),
) -> Result<LoadedWorld, LoadError> {
    let header = reader.header().clone();
    let mut loaded = header_world(&header, defs)?;
    let hashes: std::collections::BTreeMap<_, _> = reader
        .chunk_hashes()
        .unwrap_or_default()
        .iter()
        .copied()
        .collect();
    let order = save_order(&reader.coords(), loaded.view);
    let total = order.len() as u32;
    progress(0, total);
    for (number, coord) in order.into_iter().enumerate() {
        let at = checked_coord(&loaded.world_gen, coord)?;
        let bytes = reader.chunk(coord)?.ok_or(SaveError::Truncated)?;
        let tiles = codec::decode(&bytes).map_err(|error| LoadError::Chunk { coord, error })?;
        if tiles
            .iter()
            .any(|tile| usize::from(tile.material().0) >= header.materials.len())
        {
            return Err(LoadError::Save(SaveError::Corrupt(format!(
                "chunk {coord:?} uses an unknown material index"
            ))));
        }
        if hashes
            .get(&coord)
            .is_some_and(|&expected| crate::chunk::tiles_hash(&tiles) != expected)
        {
            return Err(LoadError::Chunk {
                coord,
                error: CodecError::Saved("logical hash mismatch".into()),
            });
        }
        loaded.store.insert_validated(at, Chunk::Compressed(bytes));
        loaded.store.settle(at);
        progress(number as u32 + 1, total);
    }
    for coord in &header.awake {
        let at = checked_coord(&loaded.world_gen, *coord)?;
        loaded.store.wake(&loaded.world_gen, at);
    }
    Ok(loaded)
}

pub(crate) fn header_world(
    header: &SaveHeader,
    defs: &[MaterialDef],
) -> Result<LoadedWorld, LoadError> {
    let [width, depth, levels, surface_level, sea_level] = header.config;
    let config = WorldConfig {
        width,
        depth,
        levels,
        surface_level,
        sea_level,
    };
    let registry = MaterialRegistry::rebuild(&header.materials, defs)
        .map_err(|e| LoadError::World(GenError::Registry(e)))?;
    if registry.ids().len() != header.materials.len() {
        return Err(LoadError::Save(SaveError::Corrupt(
            "material identifiers are repeated".into(),
        )));
    }
    let continent = ContinentMap::from_bytes(&header.continent).map_err(LoadError::World)?;
    let world_gen = WorldGen::from_parts(header.seed, config, continent, &registry)
        .map_err(LoadError::World)?;
    Ok(LoadedWorld {
        world_gen,
        registry,
        store: ChunkStore::default(),
        tick: header.tick,
        speed: header.speed,
        view: IVec3::from_array(header.view),
    })
}

pub(crate) fn checked_coord(
    generator: &WorldGen,
    coord: [i32; 3],
) -> Result<ChunkCoord, LoadError> {
    let at = IVec3::from_array(coord);
    if at.cmpge(IVec3::ZERO).all() && at.cmplt(generator.config.chunk_extent()).all() {
        Ok(ChunkCoord(at))
    } else {
        Err(LoadError::Save(SaveError::Corrupt(format!(
            "chunk {coord:?} is outside the world"
        ))))
    }
}
