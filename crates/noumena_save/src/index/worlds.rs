//! Format-6 multi-world metadata and versioned session block decoding/writing helpers.

use super::metadata::{
    ColonySaveMeta, EventSaveMeta, FactionSaveMeta, MAX_COLONY_META_BYTES, MAX_EVENT_META_BYTES,
    MAX_FACTION_META_BYTES, decode_block, encode_bounded,
};
use crate::SaveError;
use crate::header::{read_bounded_block, write_block};
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek};

/// Bounded limit (16 MiB) for the format-6 multi-world atlas block.
pub const MAX_WORLD_META_BYTES: u32 = 16 << 20;
/// Bounded limit (16 MiB) for the format-7 Living Settlements state block.
pub const MAX_SETTLEMENT_META_BYTES: u32 = 16 << 20;

/// Format-7 Living Settlements state snapshot (deterministic continuation + migration target).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementSaveMeta {
    pub tick: u64,
    pub revision: u64,
    pub state_hash: u64,
    pub payload: Vec<u8>,
}

/// One world persisted inside a multi-world save (focused or background tier).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedWorldRecord {
    pub world_id: u32,
    pub seed: u64,
    pub words: Vec<String>,
    pub tick: u64,
    pub state_hash: u64,
    pub focused: bool,
    /// Encoded background-tier record (`WR01`) so background worlds resume identically.
    pub background_bytes: Vec<u8>,
}

/// Format-6 multi-world atlas block: gate progress, discovered words, and every world's record.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiWorldSaveMeta {
    pub focused_world: u32,
    pub gate_state: u8,
    pub gate_research: u16,
    pub discovered_words: Vec<String>,
    pub worlds: Vec<SavedWorldRecord>,
}

/// Optional versioned session extension blocks passed to the save writer.
#[derive(Default)]
pub(super) struct SessionBlocks<'a> {
    pub mods: Option<&'a [u8]>,
    pub colony: Option<&'a [u8]>,
    pub events: Option<&'a [u8]>,
    pub worlds: Option<&'a [u8]>,
    pub settlement: Option<&'a [u8]>,
    pub factions: Option<&'a [u8]>,
}

impl SessionBlocks<'_> {
    pub(super) fn format_version(&self) -> u32 {
        if self.factions.is_some() {
            8
        } else if self.settlement.is_some() {
            7
        } else if self.worlds.is_some() {
            6
        } else if self.events.is_some() {
            5
        } else if self.colony.is_some() {
            4
        } else if self.mods.is_some() {
            3
        } else {
            2
        }
    }

    pub(super) fn write_all(&self, out: &mut Vec<u8>) -> Result<(), SaveError> {
        for block in [
            self.mods,
            self.colony,
            self.events,
            self.worlds,
            self.settlement,
            self.factions,
        ]
        .into_iter()
        .flatten()
        {
            write_block(out, block)?;
        }
        Ok(())
    }
}

pub(super) struct DecodedSession {
    pub session: (crate::ecology::v3::EcologyData, crate::mods::Envelope),
    pub colony: Option<ColonySaveMeta>,
    pub events: Option<EventSaveMeta>,
    pub worlds: Option<MultiWorldSaveMeta>,
    pub settlement: Option<SettlementSaveMeta>,
    pub factions: Option<FactionSaveMeta>,
}

pub(super) fn read_v3_plus<R: Read + Seek>(
    file: &mut R,
    file_len: u64,
    version: u32,
) -> Result<DecodedSession, SaveError> {
    let eco = read_bounded_block(
        file,
        file_len,
        "ecology",
        crate::mods::decode::MAX_ECOLOGY_BYTES,
    )?;
    let eco = crate::mods::decode::ecology(&eco)?;
    let mods = read_bounded_block(file, file_len, "mod state", crate::mods::MAX_ENVELOPE_BYTES)?;
    let session = (eco, crate::mods::decode::envelope(&mods)?);
    let colony = if version >= 4 {
        let b = read_bounded_block(file, file_len, "colony metadata", MAX_COLONY_META_BYTES)?;
        Some(decode_block(&b, "colony metadata")?)
    } else {
        None
    };
    let events = if version >= 5 {
        let b = read_bounded_block(file, file_len, "event metadata", MAX_EVENT_META_BYTES)?;
        Some(decode_block(&b, "event metadata")?)
    } else {
        None
    };
    let worlds = if version >= 6 {
        let b = read_bounded_block(file, file_len, "multi-world metadata", MAX_WORLD_META_BYTES)?;
        Some(decode_block(&b, "multi-world metadata")?)
    } else {
        None
    };
    let settlement = if version >= 7 {
        let b = read_bounded_block(
            file,
            file_len,
            "settlement metadata",
            MAX_SETTLEMENT_META_BYTES,
        )?;
        Some(decode_block(&b, "settlement metadata")?)
    } else {
        None
    };
    let factions = if version >= 8 {
        let b = read_bounded_block(file, file_len, "faction metadata", MAX_FACTION_META_BYTES)?;
        Some(decode_block(&b, "faction metadata")?)
    } else {
        None
    };
    Ok(DecodedSession {
        session,
        colony,
        events,
        worlds,
        settlement,
        factions,
    })
}

pub(super) struct SessionMeta<'a> {
    pub colony: &'a ColonySaveMeta,
    pub events: Option<&'a EventSaveMeta>,
    pub worlds: Option<&'a MultiWorldSaveMeta>,
    pub settlement: Option<&'a SettlementSaveMeta>,
    pub factions: Option<&'a FactionSaveMeta>,
}

pub(super) struct EncodedMeta {
    pub mods: Vec<u8>,
    pub colony: Vec<u8>,
    pub events: Option<Vec<u8>>,
    pub worlds: Option<Vec<u8>>,
    pub settlement: Option<Vec<u8>>,
    pub factions: Option<Vec<u8>>,
}

impl EncodedMeta {
    pub(super) fn as_blocks(&self) -> SessionBlocks<'_> {
        SessionBlocks {
            mods: Some(&self.mods),
            colony: Some(&self.colony),
            events: self.events.as_deref(),
            worlds: self.worlds.as_deref(),
            settlement: self.settlement.as_deref(),
            factions: self.factions.as_deref(),
        }
    }
}

pub(super) fn encode_optional_meta(
    mods: &crate::mods::Envelope,
    meta: &SessionMeta<'_>,
) -> Result<EncodedMeta, SaveError> {
    Ok(EncodedMeta {
        mods: encode_bounded(mods, crate::mods::MAX_ENVELOPE_BYTES, "mod state")?,
        colony: encode_bounded(meta.colony, MAX_COLONY_META_BYTES, "colony metadata")?,
        events: meta
            .events
            .map(|v| encode_bounded(v, MAX_EVENT_META_BYTES, "event metadata"))
            .transpose()?,
        worlds: meta
            .worlds
            .map(|v| encode_bounded(v, MAX_WORLD_META_BYTES, "multi-world metadata"))
            .transpose()?,
        settlement: meta
            .settlement
            .map(|v| encode_bounded(v, MAX_SETTLEMENT_META_BYTES, "settlement metadata"))
            .transpose()?,
        factions: meta
            .factions
            .map(|v| encode_bounded(v, MAX_FACTION_META_BYTES, "faction metadata"))
            .transpose()?,
    })
}
