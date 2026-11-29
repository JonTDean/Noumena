//! A chunk's tiles, stored in whichever form suits its state: uniform when every tile is the same,
//! dense while active, compressed when cold or on disk. Every form hashes the same for the same tiles.

pub mod codec;
mod lifecycle;
mod store;

use xxhash_rust::xxh3::xxh3_64;

pub use codec::CodecError;
pub use lifecycle::{LifecyclePolicy, active_set};
pub use store::{ChunkEntry, ChunkStore, SavedChunk, world_hash};

use crate::config::CHUNK_TILES;
use crate::tile::Tile;

#[derive(Clone, Debug)]
pub enum Chunk {
    Uniform(Tile),
    Dense(Box<[Tile; CHUNK_TILES]>),
    /// Bytes from [`codec::encode`].
    Compressed(Vec<u8>),
    /// An indexed saved payload, verified only when explicitly requested.
    Deferred(std::sync::Arc<SavedChunk>),
}

const COMPRESSED_ACCESS: &str = "decompress before reading";

impl Chunk {
    /// # Panics
    /// On a compressed chunk; the store keeps active chunks uncompressed.
    #[must_use]
    pub fn get(&self, index: usize) -> Tile {
        match self {
            Chunk::Uniform(tile) => *tile,
            Chunk::Dense(tiles) => tiles[index],
            Chunk::Compressed(_) | Chunk::Deferred(_) => panic!("{COMPRESSED_ACCESS}"),
        }
    }

    /// Writes one tile. A uniform chunk becomes dense on its first differing write.
    ///
    /// # Panics
    /// On a compressed chunk, like [`Chunk::get`].
    pub fn set(&mut self, index: usize, tile: Tile) {
        match self {
            Chunk::Uniform(current) if *current == tile => {}
            Chunk::Uniform(current) => {
                let mut tiles = Box::new([*current; CHUNK_TILES]);
                tiles[index] = tile;
                *self = Chunk::Dense(tiles);
            }
            Chunk::Dense(tiles) => tiles[index] = tile,
            Chunk::Compressed(_) | Chunk::Deferred(_) => panic!("{COMPRESSED_ACCESS}"),
        }
    }

    /// All tiles in index order, from any form.
    pub fn to_tiles(&self) -> Result<Box<[Tile; CHUNK_TILES]>, CodecError> {
        match self {
            Chunk::Uniform(tile) => Ok(Box::new([*tile; CHUNK_TILES])),
            Chunk::Dense(tiles) => Ok(tiles.clone()),
            Chunk::Compressed(bytes) => codec::decode(bytes),
            Chunk::Deferred(saved) => codec::decode(saved.bytes()?),
        }
    }

    /// Collapses a dense chunk whose tiles are all identical to the uniform form.
    #[must_use]
    pub fn normalized(self) -> Chunk {
        match self {
            Chunk::Dense(tiles) if tiles.iter().all(|t| *t == tiles[0]) => Chunk::Uniform(tiles[0]),
            other => other,
        }
    }

    /// The compressed form of this chunk's tiles.
    pub fn compressed(&self) -> Result<Chunk, CodecError> {
        match self {
            Chunk::Compressed(bytes) => Ok(Chunk::Compressed(bytes.clone())),
            Chunk::Deferred(saved) => Ok(Chunk::Compressed(saved.bytes()?.to_vec())),
            other => Ok(Chunk::Compressed(codec::encode(&*other.to_tiles()?))),
        }
    }

    /// The dense form of a compressed chunk; uniform and dense chunks are returned unchanged.
    pub fn decompressed(&self) -> Result<Chunk, CodecError> {
        match self {
            Chunk::Compressed(bytes) => Ok(Chunk::Dense(codec::decode(bytes)?)),
            Chunk::Deferred(saved) => Ok(Chunk::Dense(codec::decode(saved.bytes()?)?)),
            other => Ok(other.clone()),
        }
    }

    /// xxh3 over the tiles' bit patterns (u32 little-endian) in index order. Never hashes encoded
    /// bytes, so the result doesn't depend on the form.
    pub fn content_hash(&self) -> Result<u64, CodecError> {
        let tiles = self.to_tiles()?;
        Ok(tiles_hash(&tiles))
    }
}

pub(crate) fn tiles_hash(tiles: &[Tile; CHUNK_TILES]) -> u64 {
    let mut bytes = Vec::with_capacity(CHUNK_TILES * 4);
    for tile in tiles {
        bytes.extend_from_slice(&tile.bits().to_le_bytes());
    }
    xxh3_64(&bytes)
}
