//! Binary codecs (`NW01` / `WR01`) for v0.7 world commands and background world records.

use super::{BackgroundWorldRecord, TravelManifest, WorldCommand};

pub const WORLD_CMD_MAGIC: [u8; 4] = *b"NW01";
pub const WORLD_REC_MAGIC: [u8; 4] = *b"WR01";

fn push_str(out: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    out.extend_from_slice(&(b.len().min(u16::MAX as usize) as u16).to_le_bytes());
    out.extend_from_slice(&b[..b.len().min(u16::MAX as usize)]);
}

fn read_str(b: &[u8], i: &mut usize) -> Option<String> {
    let len = usize::from(u16::from_le_bytes(b.get(*i..*i + 2)?.try_into().ok()?));
    *i += 2;
    let s = std::str::from_utf8(b.get(*i..*i + len)?).ok()?.to_owned();
    *i += len;
    Some(s)
}

fn read_u32(b: &[u8], i: &mut usize) -> Option<u32> {
    let v = u32::from_le_bytes(b.get(*i..*i + 4)?.try_into().ok()?);
    *i += 4;
    Some(v)
}

fn read_u64(b: &[u8], i: &mut usize) -> Option<u64> {
    let v = u64::from_le_bytes(b.get(*i..*i + 8)?.try_into().ok()?);
    *i += 8;
    Some(v)
}

#[must_use]
pub fn encode_world_command(cmd: &WorldCommand) -> Vec<u8> {
    let mut out = Vec::from(WORLD_CMD_MAGIC);
    match cmd {
        WorldCommand::ResearchGate { progress } => {
            out.push(0);
            out.extend_from_slice(&progress.to_le_bytes());
        }
        WorldCommand::BuildGate {
            stone_spent,
            ore_spent,
        } => {
            out.push(1);
            out.extend_from_slice(&stone_spent.to_le_bytes());
            out.extend_from_slice(&ore_spent.to_le_bytes());
        }
        WorldCommand::DiscoverWord { word } => {
            out.push(2);
            push_str(&mut out, word);
        }
        WorldCommand::OpenWorld { words } => {
            out.push(3);
            out.push(words.len().min(10) as u8);
            for w in words.iter().take(10) {
                push_str(&mut out, w);
            }
        }
        WorldCommand::Travel(m) => {
            out.push(4);
            for v in [
                m.from_world,
                m.to_world,
                m.pawns,
                m.food,
                m.wood,
                m.stone,
                m.ore,
            ] {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        WorldCommand::FocusWorld { world_id } => {
            out.push(5);
            out.extend_from_slice(&world_id.to_le_bytes());
        }
    }
    out
}

#[must_use]
pub fn decode_world_command(bytes: &[u8]) -> Option<WorldCommand> {
    if bytes.get(0..4) != Some(&WORLD_CMD_MAGIC) {
        return None;
    }
    let tag = *bytes.get(4)?;
    let mut i = 5;
    match tag {
        0 => {
            let p = u16::from_le_bytes(bytes.get(i..i + 2)?.try_into().ok()?);
            Some(WorldCommand::ResearchGate { progress: p })
        }
        1 => Some(WorldCommand::BuildGate {
            stone_spent: read_u32(bytes, &mut i)?,
            ore_spent: read_u32(bytes, &mut i)?,
        }),
        2 => Some(WorldCommand::DiscoverWord {
            word: read_str(bytes, &mut i)?,
        }),
        3 => {
            let n = usize::from(*bytes.get(i)?);
            i += 1;
            let mut words = Vec::with_capacity(n);
            for _ in 0..n {
                words.push(read_str(bytes, &mut i)?);
            }
            Some(WorldCommand::OpenWorld { words })
        }
        4 => Some(WorldCommand::Travel(TravelManifest {
            from_world: read_u32(bytes, &mut i)?,
            to_world: read_u32(bytes, &mut i)?,
            pawns: read_u32(bytes, &mut i)?,
            food: read_u32(bytes, &mut i)?,
            wood: read_u32(bytes, &mut i)?,
            stone: read_u32(bytes, &mut i)?,
            ore: read_u32(bytes, &mut i)?,
        })),
        5 => Some(WorldCommand::FocusWorld {
            world_id: read_u32(bytes, &mut i)?,
        }),
        _ => None,
    }
}

#[must_use]
pub fn encode_world_record(rec: &BackgroundWorldRecord) -> Vec<u8> {
    let mut out = Vec::from(WORLD_REC_MAGIC);
    out.extend_from_slice(&rec.world_id.to_le_bytes());
    out.extend_from_slice(&rec.seed.to_le_bytes());
    out.push(rec.words.len().min(10) as u8);
    for w in rec.words.iter().take(10) {
        push_str(&mut out, w);
    }
    out.push(u8::from(rec.focused));
    out.extend_from_slice(&rec.last_tick.to_le_bytes());
    out.push(rec.danger_level);
    out.push(rec.temp_offset as u8);
    out.extend_from_slice(&rec.moisture_offset.to_le_bytes());
    out.extend_from_slice(&rec.ore_permille.to_le_bytes());
    for v in [
        rec.plant_biomass,
        rec.animal_pop,
        rec.pawn_count,
        rec.food_stock,
        rec.wood_stock,
        rec.stone_stock,
        rec.ore_stock,
    ] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.push(rec.morale);
    out.extend_from_slice(&rec.state_hash.to_le_bytes());
    out
}

#[must_use]
pub fn decode_world_record(bytes: &[u8]) -> Option<BackgroundWorldRecord> {
    if bytes.get(0..4) != Some(&WORLD_REC_MAGIC) {
        return None;
    }
    let mut i = 4;
    let world_id = read_u32(bytes, &mut i)?;
    let seed = read_u64(bytes, &mut i)?;
    let n = usize::from(*bytes.get(i)?);
    i += 1;
    let mut words = Vec::with_capacity(n);
    for _ in 0..n {
        words.push(read_str(bytes, &mut i)?);
    }
    let focused = *bytes.get(i)? != 0;
    i += 1;
    let last_tick = read_u64(bytes, &mut i)?;
    let danger_level = *bytes.get(i)?;
    let temp_offset = *bytes.get(i + 1)? as i8;
    i += 2;
    let moisture_offset = i16::from_le_bytes(bytes.get(i..i + 2)?.try_into().ok()?);
    let ore_permille = u16::from_le_bytes(bytes.get(i + 2..i + 4)?.try_into().ok()?);
    i += 4;
    let plant_biomass = read_u32(bytes, &mut i)?;
    let animal_pop = read_u32(bytes, &mut i)?;
    let pawn_count = read_u32(bytes, &mut i)?;
    let food_stock = read_u32(bytes, &mut i)?;
    let wood_stock = read_u32(bytes, &mut i)?;
    let stone_stock = read_u32(bytes, &mut i)?;
    let ore_stock = read_u32(bytes, &mut i)?;
    let morale = *bytes.get(i)?;
    i += 1;
    let state_hash = read_u64(bytes, &mut i)?;
    Some(BackgroundWorldRecord {
        world_id,
        seed,
        words,
        focused,
        last_tick,
        danger_level,
        temp_offset,
        moisture_offset,
        ore_permille,
        plant_biomass,
        animal_pop,
        pawn_count,
        food_stock,
        wood_stock,
        stone_stock,
        ore_stock,
        morale,
        state_hash,
    })
}
