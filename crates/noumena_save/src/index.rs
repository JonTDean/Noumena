//! Writing a save atomically.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

use crate::header::write_block;
use crate::{MAGIC, SAVE_FORMAT_VERSION, SaveData, SaveError};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct IndexEntry {
    coord: [i32; 3],
    /// From the start of the chunk bytes.
    offset: u64,
    len: u32,
    checksum: u64,
}

fn to_postcard<T: Serialize>(value: &T) -> Result<Vec<u8>, SaveError> {
    postcard::to_stdvec(value).map_err(|e| SaveError::Corrupt(e.to_string()))
}

fn encode(data: &SaveData) -> Result<Vec<u8>, SaveError> {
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
    out.extend_from_slice(&SAVE_FORMAT_VERSION.to_le_bytes());
    write_block(&mut out, &to_postcard(&data.header)?);
    write_block(&mut out, &to_postcard(&index)?);
    for (_, bytes) in &data.chunks {
        out.extend_from_slice(bytes);
    }
    Ok(out)
}

/// Writes `data` to `path` atomically: to `path.with_extension("tmp")`, synced, then renamed over
/// `path`. On any error the temporary file is removed and an existing save is left as it was.
pub fn write_save(path: &Path, data: &SaveData) -> Result<(), SaveError> {
    let bytes = encode(data)?;
    let tmp = path.with_extension("tmp");
    let result = (|| -> std::io::Result<()> {
        let mut file = File::create(&tmp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            File::open(dir).and_then(|d| d.sync_all()).ok();
        }
        Ok(())
    })();
    if result.is_err() {
        fs::remove_file(&tmp).ok();
    }
    result.map_err(SaveError::Io)
}
