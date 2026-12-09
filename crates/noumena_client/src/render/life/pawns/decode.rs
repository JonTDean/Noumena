//! Binary record decoders for authoritative v0.4 colony snapshots (`PW01`, `BP01`, `IS01`, `ZN01`, `CM01`).

use super::PawnView;
use crate::render::character::CharacterSpec;
use bevy::prelude::IVec3;
use noumena_mod_sdk::schema::{Facing, PawnAction};

fn read_i32(b: &[u8], off: usize) -> Option<i32> {
    Some(i32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

pub(super) fn decode_coord_tag(b: &[u8], magic: &[u8; 4]) -> Option<(IVec3, u8)> {
    if b.get(0..4) != Some(magic.as_slice()) || b.len() < 17 {
        return None;
    }
    Some((
        IVec3::new(read_i32(b, 4)?, read_i32(b, 8)?, read_i32(b, 12)?),
        b[16],
    ))
}

pub(super) fn decode_blueprint(b: &[u8]) -> Option<(IVec3, u8, bool)> {
    let (p, t) = decode_coord_tag(b, b"BP01")?;
    let built = if b.len() >= 25 {
        let done = u16::from_le_bytes(b.get(21..23)?.try_into().ok()?);
        let total = u16::from_le_bytes(b.get(23..25)?.try_into().ok()?);
        total > 0 && done >= total
    } else {
        false
    };
    Some((p, t, built))
}

pub(super) fn decode_item(b: &[u8]) -> Option<(IVec3, u8, u16)> {
    let (p, k) = decode_coord_tag(b, b"IS01")?;
    let n = u16::from_le_bytes(b.get(17..19)?.try_into().ok()?);
    Some((p, k, n))
}

pub(super) fn decode_zone(b: &[u8]) -> Option<(IVec3, IVec3, u8)> {
    if b.get(0..4) != Some(b"ZN01".as_slice()) || b.len() < 29 {
        return None;
    }
    let min = IVec3::new(read_i32(b, 4)?, read_i32(b, 8)?, read_i32(b, 12)?);
    let max = IVec3::new(read_i32(b, 16)?, read_i32(b, 20)?, read_i32(b, 24)?);
    Some((min, max, b[28]))
}

pub(super) fn decode_meta(b: &[u8]) -> Option<(bool, u64)> {
    if b.get(0..4) != Some(b"CM01".as_slice()) || b.len() < 13 {
        return None;
    }
    Some((b[4] != 0, u64::from_le_bytes(b[5..13].try_into().ok()?)))
}

pub(super) fn decode_pawn(id: u64, b: &[u8], spec: Option<&CharacterSpec>) -> Option<PawnView> {
    if b.get(0..4) != Some(b"PW01".as_slice()) || b.len() < 76 {
        return None;
    }
    let pos = IVec3::new(read_i32(b, 4)?, read_i32(b, 8)?, read_i32(b, 12)?);
    let facing = Facing::from_u8(b[16])?;
    let action = PawnAction::from_u8(b[17])?;
    let is_hero = b[18] != 0;
    let calling = b[19];
    let skills: [u8; 5] = b[20..25].try_into().ok()?;
    let needs = [
        u16::from_le_bytes(b[35..37].try_into().ok()?),
        u16::from_le_bytes(b[37..39].try_into().ok()?),
        u16::from_le_bytes(b[39..41].try_into().ok()?),
        u16::from_le_bytes(b[41..43].try_into().ok()?),
    ];
    let mood = b[43];
    let health = b[44];
    let work_priorities: [u8; 5] = b[47..52].try_into().ok()?;
    let mut inventory = [0u16; 7];
    for i in 0..7 {
        inventory[i] = u16::from_le_bytes(b[52 + i * 2..54 + i * 2].try_into().ok()?);
    }
    Some(PawnView {
        id,
        pos,
        facing,
        action,
        is_hero,
        calling,
        skills,
        needs,
        mood,
        health,
        work_priorities,
        inventory,
        name: format!("Pawn {id}"),
        spec: spec.cloned().unwrap_or_default(),
    })
}
