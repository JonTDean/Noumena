//! The continent map's save encoding: `NCM` plus a version byte, then cell size and dimensions
//! (u32 LE each), then the layers in order (elevation as i16 LE, temperature, moisture, biome,
//! river), one value per cell.

use super::{BIOMES, CELL_TILES, ContinentMap};
use crate::worldgen::GenError;

const MAGIC: &[u8; 4] = b"NCM\x01";
const HEADER: usize = 16;
/// Bytes per cell across all layers.
const PER_CELL: usize = 6;

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

impl ContinentMap {
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER + self.elevation.len() * PER_CELL);
        out.extend_from_slice(MAGIC);
        for value in [self.cell, self.cells_x, self.cells_y] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        for e in &self.elevation {
            out.extend_from_slice(&e.to_le_bytes());
        }
        out.extend(self.temperature.iter().map(|t| t.to_le_bytes()[0]));
        out.extend_from_slice(&self.moisture);
        out.extend(self.biome.iter().map(|b| *b as u8));
        out.extend(self.river.iter().map(|r| u8::from(*r)));
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<ContinentMap, GenError> {
        if bytes.len() < HEADER || &bytes[..4] != MAGIC {
            return Err(GenError::ContinentData("not a version 1 continent map"));
        }
        let (cell, cells_x, cells_y) =
            (read_u32(bytes, 4), read_u32(bytes, 8), read_u32(bytes, 12));
        if cell != CELL_TILES || cells_x == 0 || cells_y == 0 {
            return Err(GenError::ContinentData("unsupported continent dimensions"));
        }
        let cells = (cells_x as usize).checked_mul(cells_y as usize);
        let expected = cells
            .and_then(|n| n.checked_mul(PER_CELL))
            .and_then(|n| n.checked_add(HEADER));
        if expected != Some(bytes.len()) {
            return Err(GenError::ContinentData(
                "continent map length doesn't match its size",
            ));
        }
        let n = cells.unwrap_or_default();
        let layer = |i: usize| &bytes[HEADER + 2 * n + (i - 2) * n..][..n];
        let elevation = bytes[HEADER..HEADER + 2 * n]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair))
            .collect();
        let biome = layer(4)
            .iter()
            .map(|b| BIOMES.get(usize::from(*b)).copied())
            .collect::<Option<Vec<_>>>()
            .ok_or(GenError::ContinentData("unknown biome"))?;
        let river = layer(5)
            .iter()
            .map(|r| match r {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(GenError::ContinentData("invalid river flag"))?;
        Ok(ContinentMap {
            cell,
            cells_x,
            cells_y,
            elevation,
            temperature: layer(2).iter().map(|t| i8::from_le_bytes([*t])).collect(),
            moisture: layer(3).to_vec(),
            biome,
            river,
        })
    }
}
