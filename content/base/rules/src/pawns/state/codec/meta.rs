//! Wire encoding and decoding for [`ColonyMetaRecord`].

use super::{BinReader, malformed, put_coord};
use crate::pawns::state::world_objects::{ColonyMetaRecord, DesignationEntry};
use noumena_mod_sdk::HostResult;

const META_MAGIC: &[u8; 4] = b"CM01";

impl ColonyMetaRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.designations.len() * 29);
        out.extend_from_slice(META_MAGIC);
        out.push(u8::from(self.avatar_mode));
        out.extend_from_slice(&self.avatar_entity.to_le_bytes());
        match self.rally_point {
            None => out.push(0),
            Some(c) => {
                out.push(1);
                put_coord(&mut out, c);
            }
        }
        out.extend_from_slice(&self.ability_pulses.to_le_bytes());
        out.extend_from_slice(&self.custom_jobs_completed.to_le_bytes());
        let cap = self.designations.len().min(120);
        out.extend_from_slice(&(cap as u16).to_le_bytes());
        for d in self.designations.iter().take(cap) {
            put_coord(&mut out, d.pos);
            out.push(d.kind);
            out.extend_from_slice(&d.reserved_by.to_le_bytes());
            out.extend_from_slice(&d.lease_until.to_le_bytes());
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = BinReader::frame(bytes, META_MAGIC)?;
        let avatar_mode = r.array::<1>()?[0] != 0;
        let avatar_entity = u64::from_le_bytes(r.array()?);
        let rally_point = match r.array::<1>()?[0] {
            0 => None,
            1 => Some(r.coord()?),
            _ => return Err(malformed("rally")),
        };
        let ability_pulses = r.u32()?;
        let custom_jobs_completed = r.u32()?;
        let n = usize::from(u16::from_le_bytes(r.array()?));
        let mut designations = Vec::with_capacity(n);
        for _ in 0..n {
            designations.push(DesignationEntry {
                pos: r.coord()?,
                kind: r.array::<1>()?[0],
                reserved_by: u64::from_le_bytes(r.array()?),
                lease_until: u64::from_le_bytes(r.array()?),
            });
        }
        r.end()?;
        Ok(Self {
            avatar_mode,
            avatar_entity,
            rally_point,
            ability_pulses,
            custom_jobs_completed,
            designations,
        })
    }
}
