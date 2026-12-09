//! Writing a save atomically, and reading one: header and index up front, chunks on request.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

use crate::ecology::EcologyData;
use crate::header::{SleepCounters, decode_header, read_block};
use crate::{MAGIC, SaveError, SaveHeader, migrate};

mod encode;
mod metadata;
mod worlds;
mod write;
pub use metadata::{ColonySaveMeta, EventSaveMeta, FactionSaveMeta};
pub use worlds::{MultiWorldSaveMeta, SavedWorldRecord, SettlementSaveMeta};
pub use write::{
    write_save, write_save_ecology, write_save_indexed, write_save_with_sleep, write_session,
    write_session_with_colony, write_session_with_events, write_session_with_factions,
    write_session_with_settlement, write_session_with_worlds,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct IndexEntry {
    coord: [i32; 3],
    /// From the start of the chunk bytes.
    offset: u64,
    len: u32,
    checksum: u64,
}

/// An open save: its header and index are read and checked; chunks are read when asked for.
#[derive(Debug)]
pub struct SaveReader {
    file: File,
    header: SaveHeader,
    sleep: SleepCounters,
    ecology: Option<EcologyData>,
    session: Option<(crate::ecology::v3::EcologyData, crate::mods::Envelope)>,
    colony: Option<ColonySaveMeta>,
    events: Option<EventSaveMeta>,
    worlds: Option<MultiWorldSaveMeta>,
    settlement: Option<SettlementSaveMeta>,
    factions: Option<FactionSaveMeta>,
    order: Vec<[i32; 3]>,
    index: BTreeMap<[i32; 3], IndexEntry>,
    chunks_start: u64,
    hashes: Option<metadata::ChunkHashes>,
    payload_reads: usize,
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
        // Dispatch before decoding: v1 has the frozen terrain header/index and no ecology block.
        let has_ecology = match version {
            1 => false,
            2..=8 => true,
            0 => return Err(SaveError::Corrupt("format zero never existed".into())),
            found => {
                return Err(SaveError::UnsupportedVersion {
                    found,
                    supported: crate::SAVE_FORMAT_VERSION,
                });
            }
        };
        let (header, sleep) = decode_header(&read_block(&mut file, file_len, "header")?)?;
        if header.format_version != version {
            return Err(SaveError::Corrupt(
                "the header's version doesn't match the file's".into(),
            ));
        }
        let header = migrate::upgrade(header)?;
        let (entries, hashes) = metadata::decode(&read_block(&mut file, file_len, "index")?)?;
        let (mut session, mut colony, mut events, mut worlds, mut settlement, mut factions) =
            (None, None, None, None, None, None);
        let ecology = if version >= 3 {
            let dec = worlds::read_v3_plus(&mut file, file_len, version)?;
            session = Some(dec.session);
            colony = dec.colony;
            events = dec.events;
            worlds = dec.worlds;
            settlement = dec.settlement;
            factions = dec.factions;
            None
        } else if has_ecology {
            let bytes = read_block(&mut file, file_len, "ecology")?;
            Some(metadata::decode_block(&bytes, "ecology")?)
        } else {
            Some(EcologyData::default())
        };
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
            ecology,
            session,
            colony,
            events,
            worlds,
            settlement,
            factions,
            order,
            index,
            chunks_start,
            hashes,
            payload_reads: 0,
        })
    }

    #[must_use]
    pub fn header(&self) -> &SaveHeader {
        &self.header
    }

    /// Move the authoritative payload out before the chunk store retains this reader.
    pub fn take_ecology(&mut self) -> Option<EcologyData> {
        self.ecology.take()
    }

    /// Take both authoritative format-3/4 blocks, leaving the terrain index open.
    pub fn take_session(
        &mut self,
    ) -> Option<(crate::ecology::v3::EcologyData, crate::mods::Envelope)> {
        self.session.take()
    }

    /// Take the format-4/5 colony control metadata block (absent when migrating v1-v3 saves).
    pub fn take_colony_meta(&mut self) -> Option<ColonySaveMeta> {
        self.colony.take()
    }

    /// Take the format-5+ event & director metadata block (absent when migrating v1-v4 saves).
    pub fn take_event_meta(&mut self) -> Option<EventSaveMeta> {
        self.events.take()
    }

    /// Take the format-6+ multi-world atlas block (absent when migrating v1-v5 saves).
    pub fn take_multi_world_meta(&mut self) -> Option<MultiWorldSaveMeta> {
        self.worlds.take()
    }

    /// Take the format-7 Living Settlements block (absent when migrating v1-v6 saves).
    pub fn take_settlement_meta(&mut self) -> Option<SettlementSaveMeta> {
        self.settlement.take()
    }

    /// Take the format-8 Factions & Conflict block (absent when migrating v1-v7 saves).
    pub fn take_faction_meta(&mut self) -> Option<FactionSaveMeta> {
        self.factions.take()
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

    /// Logical hash commitments, when written by a deferred-load-aware writer.
    pub fn chunk_hashes(&self) -> Option<&[([i32; 3], u64)]> {
        self.hashes.as_deref()
    }

    /// Actual indexed payload read attempts; opening the header/index does not read payloads.
    pub fn payload_reads(&self) -> usize {
        self.payload_reads
    }

    /// One chunk's bytes, checked against its checksum; `None` if the save doesn't hold it.
    pub fn chunk(&mut self, coord: [i32; 3]) -> Result<Option<Vec<u8>>, SaveError> {
        let Some(entry) = self.index.get(&coord).copied() else {
            return Ok(None);
        };
        self.payload_reads += 1;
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
