//! The chunk codec, used for cold chunks and saves. Before compression the layout is: palette length
//! (u16 LE), index width in bits (u8), the palette's distinct tile bits sorted ascending (u32 LE
//! each), then one bit-packed palette index per tile, least significant bit first. The whole buffer
//! is then compressed with zstd at level 3.

use std::fmt;

use crate::config::CHUNK_TILES;
use crate::tile::{Tile, TileError};

const ZSTD_LEVEL: i32 = 3;
const HEADER: usize = 3;
/// The largest valid buffer: a full palette at 14-bit indices.
const MAX_PLAIN: usize = HEADER + CHUNK_TILES * 4 + CHUNK_TILES * 14 / 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecError {
    /// Deferred saved payload failed IO or semantic validation.
    Saved(String),
    /// The zstd frame is damaged or decompresses past the largest valid chunk.
    Zstd(String),
    /// The buffer's length doesn't match what its header describes.
    Length {
        expected: usize,
        found: usize,
    },
    /// The palette must hold between 1 and 16,384 entries.
    PaletteLength(usize),
    /// The stored index width doesn't match the palette length.
    IndexWidth {
        expected: u8,
        found: u8,
    },
    /// Palette entries must be distinct and sorted ascending.
    PaletteOrder,
    /// A packed index points past the palette.
    IndexOutOfRange(usize),
    Tile(TileError),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Saved(e) => write!(f, "cannot resolve saved chunk: {e}"),
            Self::Zstd(e) => write!(f, "damaged chunk data: {e}"),
            Self::Length { expected, found } => {
                write!(f, "chunk data is {found} bytes, expected {expected}")
            }
            Self::PaletteLength(n) => write!(f, "chunk palette has {n} entries"),
            Self::IndexWidth { expected, found } => {
                write!(f, "chunk index width {found}, expected {expected}")
            }
            Self::PaletteOrder => f.write_str("chunk palette is not sorted and distinct"),
            Self::IndexOutOfRange(i) => write!(f, "chunk palette index {i} is out of range"),
            Self::Tile(e) => write!(f, "chunk holds an invalid tile: {e}"),
        }
    }
}

impl std::error::Error for CodecError {}

/// Bits needed to index a palette of `len` entries; 0 for a single entry.
fn index_width(len: usize) -> u8 {
    (usize::BITS - (len - 1).leading_zeros()) as u8
}

fn packed_len(width: u8) -> usize {
    (CHUNK_TILES * usize::from(width)).div_ceil(8)
}

#[must_use]
pub fn encode(tiles: &[Tile; CHUNK_TILES]) -> Vec<u8> {
    let mut palette: Vec<u32> = tiles.iter().map(|t| t.bits()).collect();
    palette.sort_unstable();
    palette.dedup();
    let width = index_width(palette.len());
    let mut plain = Vec::with_capacity(HEADER + palette.len() * 4 + packed_len(width));
    plain.extend_from_slice(&(palette.len() as u16).to_le_bytes());
    plain.push(width);
    for bits in &palette {
        plain.extend_from_slice(&bits.to_le_bytes());
    }
    let (mut acc, mut filled) = (0u64, 0u32);
    for tile in tiles {
        let index = palette.binary_search(&tile.bits()).unwrap_or_default() as u64;
        acc |= index << filled;
        filled += u32::from(width);
        while filled >= 8 {
            plain.push(acc as u8);
            acc >>= 8;
            filled -= 8;
        }
    }
    if filled > 0 {
        plain.push(acc as u8);
    }
    zstd::bulk::compress(&plain, ZSTD_LEVEL).expect("zstd compresses an in-memory buffer")
}

pub fn decode(bytes: &[u8]) -> Result<Box<[Tile; CHUNK_TILES]>, CodecError> {
    let plain =
        zstd::bulk::decompress(bytes, MAX_PLAIN).map_err(|e| CodecError::Zstd(e.to_string()))?;
    if plain.len() < HEADER {
        return Err(CodecError::Length {
            expected: HEADER,
            found: plain.len(),
        });
    }
    let len = usize::from(u16::from_le_bytes([plain[0], plain[1]]));
    if len == 0 || len > CHUNK_TILES {
        return Err(CodecError::PaletteLength(len));
    }
    let expected = index_width(len);
    if plain[2] != expected {
        return Err(CodecError::IndexWidth {
            expected,
            found: plain[2],
        });
    }
    let total = HEADER + len * 4 + packed_len(expected);
    if plain.len() != total {
        return Err(CodecError::Length {
            expected: total,
            found: plain.len(),
        });
    }
    let palette = read_palette(&plain[HEADER..HEADER + len * 4])?;
    let mut tiles = Box::new([Tile::default(); CHUNK_TILES]);
    let packed = &plain[HEADER + len * 4..];
    let width = u32::from(expected);
    let mask = (1u64 << width) - 1;
    let (mut acc, mut filled, mut next) = (0u64, 0u32, 0usize);
    for slot in tiles.iter_mut() {
        while filled < width {
            acc |= u64::from(packed[next]) << filled;
            next += 1;
            filled += 8;
        }
        let index = (acc & mask) as usize;
        acc >>= width;
        filled -= width;
        *slot = *palette
            .get(index)
            .ok_or(CodecError::IndexOutOfRange(index))?;
    }
    Ok(tiles)
}

fn read_palette(bytes: &[u8]) -> Result<Vec<Tile>, CodecError> {
    let mut palette = Vec::with_capacity(bytes.len() / 4);
    let mut previous = None;
    for entry in bytes.as_chunks::<4>().0 {
        let bits = u32::from_le_bytes(*entry);
        if previous.is_some_and(|p| p >= bits) {
            return Err(CodecError::PaletteOrder);
        }
        previous = Some(bits);
        palette.push(Tile::from_bits(bits).map_err(CodecError::Tile)?);
    }
    Ok(palette)
}
