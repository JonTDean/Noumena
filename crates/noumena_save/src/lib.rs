//! Noumena's save format, version 4. One file holds:
//!
//! 1. the magic `NOUMENA\0` and the format version (u32 LE);
//! 2. the header block: the game version, seed, world config, material order, continent map, tick,
//!    speed, view and the chunks still awake, optionally followed by their sleep counters;
//! 3. the index block: each saved chunk's coordinate, offset, length and checksum;
//! 4. the ecology block: configuration, authoritative populations, deadlines and tier bounds;
//! 5. the mod-state block for format 3+;
//! 6. the colony UI/control metadata block for format 4;
//! 7. the chunks' bytes, one after another.
//!
//! Each block is its length (u32 LE), an xxh3 checksum (u64 LE) and a postcard payload, so a damaged
//! or truncated file is an error, never a panic. Writes go to a temporary file that is synced and
//! then renamed over the save. This crate knows nothing of the world: chunks are opaque bytes.

pub mod ecology;
mod header;
mod index;
pub mod migrate;
pub mod mods;

use std::fmt;

pub use header::SaveHeader;
pub use index::{
    ColonySaveMeta, EventSaveMeta, FactionSaveMeta, MultiWorldSaveMeta, SaveReader,
    SavedWorldRecord, SettlementSaveMeta, write_save, write_save_ecology, write_save_indexed,
    write_save_with_sleep, write_session, write_session_with_colony, write_session_with_events,
    write_session_with_factions, write_session_with_settlement, write_session_with_worlds,
};

pub const SAVE_FORMAT_VERSION: u32 = 8;
pub const MAGIC: [u8; 8] = *b"NOUMENA\0";

/// Terrain header and compressed chunks in coordinate order. Server saves pair this with ecology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveData {
    pub header: SaveHeader,
    pub chunks: Vec<([i32; 3], Vec<u8>)>,
}

#[derive(Debug)]
pub enum SaveError {
    Io(std::io::Error),
    /// Not a Noumena save.
    BadMagic,
    /// A save from a newer game.
    UnsupportedVersion {
        found: u32,
        supported: u32,
    },
    /// The file is damaged: a checksum or a structure doesn't match.
    Corrupt(String),
    /// The file ends before its contents do.
    Truncated,
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "cannot read or write the save: {e}"),
            Self::BadMagic => f.write_str("this file is not a Noumena save"),
            Self::UnsupportedVersion { found, supported } => write!(
                f,
                "this save is format version {found}, newer than this game supports (version \
                 {supported}); update the game to load it"
            ),
            Self::Corrupt(what) => write!(f, "the save is damaged: {what}"),
            Self::Truncated => f.write_str("the save is incomplete: the file ends early"),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<std::io::Error> for SaveError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            Self::Truncated
        } else {
            Self::Io(e)
        }
    }
}
