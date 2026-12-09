//! Atomic writing of the versioned header, indexed payloads and optional metadata.
use super::encode::{encode, to_postcard};
use super::metadata::persist_atomic;
use super::worlds::{SessionBlocks, SessionMeta, encode_optional_meta};
use crate::ecology::EcologyData;
use crate::{SaveData, SaveError};
use std::path::Path;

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
    let bytes = encode(
        data,
        sleep,
        hashes,
        &to_postcard(ecology)?,
        &SessionBlocks::default(),
    )?;
    persist_atomic(path, &bytes)
}

/// Write a complete format-6 session as one atomic replacement.
pub fn write_session(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
) -> Result<(), SaveError> {
    write_session_with_worlds(
        path,
        data,
        sleep,
        hashes,
        ecology,
        mods,
        &super::ColonySaveMeta::default(),
        &super::EventSaveMeta::default(),
        &super::MultiWorldSaveMeta::default(),
    )
}

/// Write a format-4 session with explicit colony control metadata.
pub fn write_session_with_colony(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
    colony: &super::ColonySaveMeta,
) -> Result<(), SaveError> {
    let meta = SessionMeta {
        colony,
        events: None,
        worlds: None,
        settlement: None,
        factions: None,
    };
    write_session_inner(path, data, sleep, hashes, ecology, mods, &meta)
}

/// Write a format-5 session with explicit colony and event metadata.
#[allow(clippy::too_many_arguments)]
pub fn write_session_with_events(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
    colony: &super::ColonySaveMeta,
    events: &super::EventSaveMeta,
) -> Result<(), SaveError> {
    let meta = SessionMeta {
        colony,
        events: Some(events),
        worlds: None,
        settlement: None,
        factions: None,
    };
    write_session_inner(path, data, sleep, hashes, ecology, mods, &meta)
}

/// Write a format-6 multi-world session as one atomic replacement.
#[allow(clippy::too_many_arguments)]
pub fn write_session_with_worlds(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
    colony: &super::ColonySaveMeta,
    events: &super::EventSaveMeta,
    worlds: &super::MultiWorldSaveMeta,
) -> Result<(), SaveError> {
    let meta = SessionMeta {
        colony,
        events: Some(events),
        worlds: Some(worlds),
        settlement: None,
        factions: None,
    };
    write_session_inner(path, data, sleep, hashes, ecology, mods, &meta)
}

/// Write a complete format-7 Living Settlements session as one atomic replacement.
#[allow(clippy::too_many_arguments)]
pub fn write_session_with_settlement(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
    colony: &super::ColonySaveMeta,
    events: &super::EventSaveMeta,
    worlds: &super::MultiWorldSaveMeta,
    settlement: &super::SettlementSaveMeta,
) -> Result<(), SaveError> {
    let meta = SessionMeta {
        colony,
        events: Some(events),
        worlds: Some(worlds),
        settlement: Some(settlement),
        factions: None,
    };
    write_session_inner(path, data, sleep, hashes, ecology, mods, &meta)
}

/// Write a complete format-8 Factions & Conflict session as one atomic replacement.
#[allow(clippy::too_many_arguments)]
pub fn write_session_with_factions(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
    colony: &super::ColonySaveMeta,
    events: &super::EventSaveMeta,
    worlds: &super::MultiWorldSaveMeta,
    settlement: &super::SettlementSaveMeta,
    factions: &super::FactionSaveMeta,
) -> Result<(), SaveError> {
    let meta = SessionMeta {
        colony,
        events: Some(events),
        worlds: Some(worlds),
        settlement: Some(settlement),
        factions: Some(factions),
    };
    write_session_inner(path, data, sleep, hashes, ecology, mods, &meta)
}

#[allow(clippy::too_many_arguments)]
fn write_session_inner(
    path: &Path,
    data: &SaveData,
    sleep: &[([i32; 3], u16)],
    hashes: Option<&[([i32; 3], u64)]>,
    ecology: &crate::ecology::v3::EcologyData,
    mods: &crate::mods::Envelope,
    meta: &SessionMeta<'_>,
) -> Result<(), SaveError> {
    let encoded = encode_optional_meta(mods, meta)?;
    let blocks = encoded.as_blocks();
    let bytes = encode(data, sleep, hashes, &to_postcard(ecology)?, &blocks)?;
    persist_atomic(path, &bytes)
}
