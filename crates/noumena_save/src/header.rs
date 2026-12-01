//! The header and the checksummed blocks it and the index are stored in.

use std::io::{Read, Seek};

use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

use crate::SaveError;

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

/// Reads one block, refusing lengths past the end of the file and payloads that fail their checksum.
pub(crate) fn read_block<R: Read + Seek>(
    file: &mut R,
    file_len: u64,
    what: &str,
) -> Result<Vec<u8>, SaveError> {
    let mut len = [0u8; 4];
    let mut checksum = [0u8; 8];
    file.read_exact(&mut len)?;
    file.read_exact(&mut checksum)?;
    let len = u64::from(u32::from_le_bytes(len));
    if file.stream_position()? + len > file_len {
        return Err(SaveError::Truncated);
    }
    let mut payload = vec![0; len as usize];
    file.read_exact(&mut payload)?;
    if xxh3_64(&payload) != u64::from_le_bytes(checksum) {
        return Err(SaveError::Corrupt(format!(
            "the {what} checksum doesn't match"
        )));
    }
    Ok(payload)
}

pub(crate) fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8], what: &str) -> Result<T, SaveError> {
    postcard::from_bytes(bytes)
        .map_err(|e| SaveError::Corrupt(format!("the {what} is unreadable: {e}")))
}
