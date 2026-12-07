//! The header and the checksummed blocks it and the index are stored in.

use std::io::{Read, Seek};

use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

use crate::SaveError;

/// Frozen terrain header prefix shared by versions 1 and 2.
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
pub(crate) fn write_block(out: &mut Vec<u8>, payload: &[u8]) -> Result<(), SaveError> {
    let len = u32::try_from(payload.len())
        .map_err(|_| SaveError::Corrupt("save block too large".into()))?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&xxh3_64(payload).to_le_bytes());
    out.extend_from_slice(payload);
    Ok(())
}

/// Reads one block, refusing lengths past the end of the file and payloads that fail their checksum.
pub(crate) fn read_block<R: Read + Seek>(
    file: &mut R,
    file_len: u64,
    what: &str,
) -> Result<Vec<u8>, SaveError> {
    read_bounded_block(file, file_len, what, u32::MAX)
}

pub(crate) fn read_bounded_block<R: Read + Seek>(
    file: &mut R,
    file_len: u64,
    what: &str,
    max: u32,
) -> Result<Vec<u8>, SaveError> {
    let mut len = [0u8; 4];
    let mut checksum = [0u8; 8];
    file.read_exact(&mut len)?;
    file.read_exact(&mut checksum)?;
    let len = u64::from(u32::from_le_bytes(len));
    if len > u64::from(max) {
        return Err(SaveError::Corrupt(format!("{what} exceeds block limit")));
    }
    if len > file_len.saturating_sub(file.stream_position()?) {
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

/// Optional extension after the original v1 header fields.
pub(crate) const SLEEP_TAG: &[u8; 4] = b"LQT1";

pub(crate) type SleepCounters = Vec<([i32; 3], u16)>;

pub(crate) fn decode_header(bytes: &[u8]) -> Result<(SaveHeader, SleepCounters), SaveError> {
    let (header, rest) = postcard::take_from_bytes(bytes)
        .map_err(|e| SaveError::Corrupt(format!("the header is unreadable: {e}")))?;
    if rest.is_empty() {
        return Ok((header, Vec::new()));
    }
    let sleep = rest
        .strip_prefix(SLEEP_TAG)
        .ok_or_else(|| SaveError::Corrupt("unknown header extension".into()))?;
    let (counters, trailing) = postcard::take_from_bytes(sleep).map_err(|e| {
        SaveError::Corrupt(format!("the liquid sleep counters are unreadable: {e}"))
    })?;
    if !trailing.is_empty() {
        return Err(SaveError::Corrupt(
            "extra bytes after liquid sleep counters".into(),
        ));
    }
    Ok((header, counters))
}
