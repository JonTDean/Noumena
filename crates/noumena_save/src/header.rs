//! The header and the checksummed blocks it and the index are stored in.

use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveHeader {
    pub format_version: u32,
    pub game_version: String,
    pub seed: u64,
    /// Width, depth, levels, surface level and sea level.
    pub config: [u32; 5],
    /// Material IDs in the world's index order.
    pub materials: Vec<String>,
    /// The continent map's own encoding.
    pub continent: Vec<u8>,
    pub tick: u64,
    /// The speed's byte: 0 paused, otherwise the multiplier.
    pub speed: u8,
    /// The tile the saving player was looking at; its chunks load first.
    pub view: [i32; 3],
    /// Chunks whose liquids were still moving. Derived state, kept so that a loaded flood continues
    /// exactly as an unsaved one would.
    pub awake: Vec<[i32; 3]>,
}

/// Length (u32 LE), xxh3 checksum (u64 LE), payload.
pub(crate) fn write_block(out: &mut Vec<u8>, payload: &[u8]) {
    let len = u32::try_from(payload.len()).expect("save blocks are under 4 GiB");
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&xxh3_64(payload).to_le_bytes());
    out.extend_from_slice(payload);
}
