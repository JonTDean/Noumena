//! Optional logical hashes and format-4/5 colony/event metadata blocks.
use super::IndexEntry;
use crate::SaveError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Format-4 client/session colony control metadata (control mode, avatar, embark site, groups).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColonySaveMeta {
    pub avatar_mode: bool,
    pub avatar_entity: u64,
    pub embark_site: Option<[i32; 3]>,
    pub selected: Vec<u64>,
}

/// Format-5 event & director metadata (director tension, active event count, pinned UI extensions).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventSaveMeta {
    pub director_tension: u16,
    pub active_events: u32,
    pub pinned_extensions: Vec<String>,
}

/// Format-8 faction, diplomacy, trade, and conflict metadata block.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactionSaveMeta {
    pub faction_count: u32,
    pub active_raids: u32,
    pub state_hash: u64,
    pub payload: Vec<u8>,
}

pub const MAX_COLONY_META_BYTES: u32 = 64 << 10;
pub const MAX_EVENT_META_BYTES: u32 = 64 << 10;
pub const MAX_FACTION_META_BYTES: u32 = 16 << 20;

const TAG: &[u8; 4] = b"HSH1";
pub type ChunkHashes = Vec<([i32; 3], u64)>;

pub(super) fn validate(
    entries: &[IndexEntry],
    hashes: &[([i32; 3], u64)],
) -> Result<(), SaveError> {
    let indexed: BTreeSet<_> = entries.iter().map(|e| e.coord).collect();
    let named: BTreeSet<_> = hashes.iter().map(|(coord, _)| *coord).collect();
    if entries.len() != indexed.len() || hashes.len() != named.len() || indexed != named {
        return Err(SaveError::Corrupt(
            "logical hashes must cover every indexed chunk exactly once".into(),
        ));
    }
    Ok(())
}

pub(super) fn encode(
    entries: &[IndexEntry],
    hashes: Option<&[([i32; 3], u64)]>,
) -> Result<Vec<u8>, SaveError> {
    let mut bytes = postcard::to_stdvec(entries).map_err(|e| SaveError::Corrupt(e.to_string()))?;
    if let Some(hashes) = hashes {
        validate(entries, hashes)?;
        bytes.extend_from_slice(TAG);
        bytes.extend_from_slice(
            &postcard::to_stdvec(hashes).map_err(|e| SaveError::Corrupt(e.to_string()))?,
        );
    }
    Ok(bytes)
}

pub(super) fn decode(bytes: &[u8]) -> Result<(Vec<IndexEntry>, Option<ChunkHashes>), SaveError> {
    let (entries, rest): (Vec<IndexEntry>, _) = postcard::take_from_bytes(bytes)
        .map_err(|e| SaveError::Corrupt(format!("the index is unreadable: {e}")))?;
    if rest.is_empty() {
        return Ok((entries, None));
    }
    let rest = rest
        .strip_prefix(TAG)
        .ok_or_else(|| SaveError::Corrupt("unknown index extension".into()))?;
    let (hashes, trailing): (ChunkHashes, _) = postcard::take_from_bytes(rest)
        .map_err(|e| SaveError::Corrupt(format!("the logical hashes are unreadable: {e}")))?;
    if !trailing.is_empty() {
        return Err(SaveError::Corrupt("trailing logical hash metadata".into()));
    }
    validate(&entries, &hashes)?;
    Ok((entries, Some(hashes)))
}

pub(super) fn decode_block<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
    label: &str,
) -> Result<T, SaveError> {
    let (data, trailing) = postcard::take_from_bytes(bytes)
        .map_err(|e| SaveError::Corrupt(format!("unreadable {label}: {e}")))?;
    if !trailing.is_empty() {
        return Err(SaveError::Corrupt(format!("trailing {label} bytes")));
    }
    Ok(data)
}

pub(super) fn encode_bounded<T: Serialize + ?Sized>(
    value: &T,
    limit: u32,
    label: &str,
) -> Result<Vec<u8>, SaveError> {
    let bytes = postcard::to_stdvec(value).map_err(|e| SaveError::Corrupt(e.to_string()))?;
    if bytes.len() > limit as usize {
        return Err(SaveError::Corrupt(format!("{label} exceeds block limit")));
    }
    Ok(bytes)
}

pub(super) fn persist_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), SaveError> {
    use std::io::Write;
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    std::fs::File::open(dir).and_then(|d| d.sync_all()).ok();
    Ok(())
}
