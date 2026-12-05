//! Atomic writing of the versioned header, indexed payloads and optional metadata.
use super::IndexEntry;
use crate::ecology::EcologyData;
use crate::header::{SLEEP_TAG, write_block};
use crate::{MAGIC, SAVE_FORMAT_VERSION, SaveData, SaveError};
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use xxhash_rust::xxh3::xxh3_64;

fn to_postcard<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, SaveError> {
    postcard::to_stdvec(value).map_err(|e| SaveError::Corrupt(e.to_string()))
}

fn encode(
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &[u8],
    mods: Option<&[u8]>,
) -> Result<Vec<u8>, SaveError> {
    let version = if mods.is_some() {
        SAVE_FORMAT_VERSION
    } else {
        2
    };
    if data.header.format_version != SAVE_FORMAT_VERSION && data.header.format_version != version {
        return Err(SaveError::Corrupt(
            "writer requires a current or matching legacy header".into(),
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
    if let Some(bytes) = mods {
        write_block(&mut out, bytes)?;
    }
    for (_, bytes) in &data.chunks {
        out.extend_from_slice(bytes);
    }
    Ok(out)
}

/// Writes a world-only save atomically, without optional liquid sleep counters.
pub fn write_save(path: &Path, data: &SaveData) -> Result<(), SaveError> {
    write_save_with_sleep(path, data, &[])
}

/// Writes to a unique temporary file in the destination directory, syncs it, then renames it.
pub fn write_save_with_sleep(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
) -> Result<(), SaveError> {
    write(path, data, sleep, None, &EcologyData::default())
}

/// Writes the index extension with every chunk's logical hash.
/// Hashes are commitments; consumers still validate the corresponding payload on demand.
pub fn write_save_indexed(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: &[([i32; 3], u64)],
) -> Result<(), SaveError> {
    write_save_ecology(path, data, sleep, hashes, &EcologyData::default())
}

/// Explicit legacy-format writer for callers holding frozen v2 ecology records.
pub fn write_save_ecology(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: &[([i32; 3], u64)],
    ecology: &EcologyData,
) -> Result<(), SaveError> {
    write(path, data, sleep, Some(hashes), ecology)
}

fn write(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &EcologyData,
) -> Result<(), SaveError> {
    let bytes = encode(data, sleep, hashes, &to_postcard(ecology)?, None)?;
    persist(path, &bytes)
}

/// Write a complete format-3 session as one atomic replacement.
pub fn write_session(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: &[([i32; 3], u64)],
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
) -> Result<(), SaveError> {
    let bytes = to_postcard(mods)?;
    if bytes.len() > crate::mods::MAX_ENVELOPE_BYTES as usize {
        return Err(SaveError::Corrupt("mod state exceeds block limit".into()));
    }
    let bytes = encode(
        data,
        sleep,
        Some(hashes),
        &to_postcard(ecology)?,
        Some(&bytes),
    )?;
    persist(path, &bytes)
}

fn persist(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    File::open(dir).and_then(|d| d.sync_all()).ok();
    Ok(())
}
