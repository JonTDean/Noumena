//! Postcard serialization and binary save image assembly.

use super::IndexEntry;
use super::worlds::SessionBlocks;
use crate::header::{SLEEP_TAG, write_block};
use crate::{MAGIC, SAVE_FORMAT_VERSION, SaveData, SaveError};
use serde::Serialize;
use xxhash_rust::xxh3::xxh3_64;

pub(super) fn to_postcard<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, SaveError> {
    postcard::to_stdvec(value).map_err(|e| SaveError::Corrupt(e.to_string()))
}

pub(super) fn encode(
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &[u8],
    blocks: &SessionBlocks<'_>,
) -> Result<Vec<u8>, SaveError> {
    let version = blocks.format_version();
    if data.header.format_version > SAVE_FORMAT_VERSION || data.header.format_version == 0 {
        return Err(SaveError::Corrupt(
            "writer requires a valid supported header version".into(),
        ));
    }
    let mut index = Vec::with_capacity(data.chunks.len());
    let mut offset = 0u64;
    for (coord, bytes) in &data.chunks {
        let len =
            u32::try_from(bytes.len()).map_err(|_| SaveError::Corrupt("chunk too large".into()))?;
        index.push(IndexEntry {
            coord: *coord,
            offset,
            len,
            checksum: xxh3_64(bytes),
        });
        offset += u64::from(len);
    }
    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&version.to_le_bytes());
    let mut disk_header = data.header.clone();
    disk_header.format_version = version;
    let mut header = to_postcard(&disk_header)?;
    if !sleep.is_empty() {
        header.extend_from_slice(SLEEP_TAG);
        header.extend_from_slice(&to_postcard(sleep)?);
    }
    write_block(&mut out, &header)?;
    write_block(&mut out, &super::metadata::encode(&index, hashes)?)?;
    write_block(&mut out, ecology)?;
    blocks.write_all(&mut out)?;
    for (_, bytes) in &data.chunks {
        out.extend_from_slice(bytes);
    }
    Ok(out)
}
