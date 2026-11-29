//! Writing a save atomically, and reading one: header and index up front, chunks on request.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

use crate::header::{SLEEP_TAG, SleepCounters, decode, decode_header, read_block, write_block};
use crate::{MAGIC, SAVE_FORMAT_VERSION, SaveData, SaveError, SaveHeader, migrate};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct IndexEntry {
    coord: [i32; 3],
    /// From the start of the chunk bytes.
    offset: u64,
    len: u32,
    checksum: u64,
}

fn to_postcard<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, SaveError> {
    postcard::to_stdvec(value).map_err(|e| SaveError::Corrupt(e.to_string()))
}

fn encode(data: &SaveData, sleep: &[([i32; 3], u16)]) -> Result<Vec<u8>, SaveError> {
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
    let mut header = to_postcard(&data.header)?;
    if !sleep.is_empty() {
        header.extend_from_slice(SLEEP_TAG);
        header.extend_from_slice(&to_postcard(sleep)?);
    }
    write_block(&mut out, &header)?;
    write_block(&mut out, &to_postcard(&index)?)?;
    for (_, bytes) in &data.chunks {
        out.extend_from_slice(bytes);
    }
    Ok(out)
}

/// Writes a version 1 save atomically, without optional liquid sleep counters.
pub fn write_save(path: &Path, data: &SaveData) -> Result<(), SaveError> {
    write_save_with_sleep(path, data, &[])
}

/// Writes to a unique temporary file in the destination directory, syncs it, then renames it.
pub fn write_save_with_sleep(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
) -> Result<(), SaveError> {
    let bytes = encode(data, sleep)?;
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    File::open(dir).and_then(|d| d.sync_all()).ok();
    Ok(())
}

/// An open save: its header and index are read and checked; chunks are read when asked for.
pub struct SaveReader {
    file: File,
    header: SaveHeader,
    sleep: SleepCounters,
    order: Vec<[i32; 3]>,
    index: BTreeMap<[i32; 3], IndexEntry>,
    chunks_start: u64,
}

impl SaveReader {
    pub fn open(path: &Path) -> Result<SaveReader, SaveError> {
        let mut file = File::open(path)?;
        let file_len = file.metadata()?.len();
        let mut magic = Vec::with_capacity(MAGIC.len());
        (&mut file)
            .take(MAGIC.len() as u64)
            .read_to_end(&mut magic)?;
        if magic[..] != MAGIC[..magic.len()] {
            return Err(SaveError::BadMagic);
        }
        if magic.len() < MAGIC.len() {
            return Err(SaveError::Truncated);
        }
        let mut version = [0u8; 4];
        file.read_exact(&mut version)?;
        let version = u32::from_le_bytes(version);
        if version > SAVE_FORMAT_VERSION {
            return Err(SaveError::UnsupportedVersion {
                found: version,
                supported: SAVE_FORMAT_VERSION,
            });
        }
        let (header, sleep) = decode_header(&read_block(&mut file, file_len, "header")?)?;
        if header.format_version != version {
            return Err(SaveError::Corrupt(
                "the header's version doesn't match the file's".into(),
            ));
        }
        let header = migrate::upgrade(header)?;
        let entries: Vec<IndexEntry> = decode(&read_block(&mut file, file_len, "index")?, "index")?;
        let chunks_start = file.stream_position()?;
        let mut index = BTreeMap::new();
        for entry in &entries {
            if entry
                .offset
                .checked_add(u64::from(entry.len))
                .is_none_or(|end| end > file_len - chunks_start)
            {
                return Err(SaveError::Truncated);
            }
            if index.insert(entry.coord, *entry).is_some() {
                return Err(SaveError::Corrupt(format!(
                    "chunk {:?} is saved twice",
                    entry.coord
                )));
            }
        }
        let order = entries.iter().map(|e| e.coord).collect();
        Ok(SaveReader {
            file,
            header,
            sleep,
            order,
            index,
            chunks_start,
        })
    }

    #[must_use]
    pub fn header(&self) -> &SaveHeader {
        &self.header
    }

    /// The optional liquid quiet counters stored by the server.
    #[must_use]
    pub fn liquid_sleep(&self) -> &[([i32; 3], u16)] {
        &self.sleep
    }

    /// The saved chunks' coordinates, in the order they were written.
    #[must_use]
    pub fn coords(&self) -> Vec<[i32; 3]> {
        self.order.clone()
    }

    /// One chunk's bytes, checked against its checksum; `None` if the save doesn't hold it.
    pub fn chunk(&mut self, coord: [i32; 3]) -> Result<Option<Vec<u8>>, SaveError> {
        let Some(entry) = self.index.get(&coord).copied() else {
            return Ok(None);
        };
        self.file
            .seek(SeekFrom::Start(self.chunks_start + entry.offset))?;
        let mut bytes = vec![0; entry.len as usize];
        self.file.read_exact(&mut bytes)?;
        if xxh3_64(&bytes) != entry.checksum {
            return Err(SaveError::Corrupt(format!(
                "chunk {coord:?} fails its checksum"
            )));
        }
        Ok(Some(bytes))
    }
}
