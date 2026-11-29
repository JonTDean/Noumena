//! Optional logical hashes follow the original v1 index vector inside its checksum.
use super::IndexEntry;
use crate::SaveError;
use std::collections::BTreeSet;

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
