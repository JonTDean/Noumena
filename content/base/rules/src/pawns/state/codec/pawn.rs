//! Wire encoding and decoding for [`PawnRecord`].

use super::{BinReader, decode_job, encode_job, malformed, put_coord};
use crate::pawns::state::PawnRecord;
use noumena_mod_sdk::{
    HostResult,
    schema::{Facing, ItemKind, PawnAction},
};

const MAGIC: &[u8; 4] = b"PW01";

impl PawnRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(128);
        out.extend_from_slice(MAGIC);
        put_coord(&mut out, self.pos);
        out.extend_from_slice(&[
            self.facing as u8,
            self.action as u8,
            u8::from(self.is_hero),
            self.calling,
        ]);
        out.extend_from_slice(&self.skills);
        for v in self.xp {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in self.needs {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&[self.mood, self.health]);
        out.extend_from_slice(&self.ability_cd.to_le_bytes());
        out.extend_from_slice(&self.work_priorities);
        for v in self.inventory {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.push(self.active_slot);
        match self.carrying {
            None => out.push(0),
            Some((k, n)) => {
                out.extend_from_slice(&[1, k as u8]);
                out.extend_from_slice(&n.to_le_bytes());
            }
        }
        encode_job(&mut out, self.job);
        out.extend_from_slice(&self.job_progress.to_le_bytes());
        let rels = self.relationships.len().min(8);
        out.push(rels as u8);
        for &(peer, score) in self.relationships.iter().take(rels) {
            out.extend_from_slice(&peer.to_le_bytes());
            out.push(score as u8);
        }
        let nb = self.name.as_bytes();
        out.extend_from_slice(&(nb.len() as u32).to_le_bytes());
        out.extend_from_slice(nb);
        out.extend_from_slice(&self.last_tick.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = BinReader::frame(bytes, MAGIC)?;
        let pos = r.coord()?;
        let [f, a, hero, calling] = r.array::<4>()?;
        let facing = Facing::from_u8(f).ok_or_else(|| malformed("facing"))?;
        let action = PawnAction::from_u8(a).ok_or_else(|| malformed("action"))?;
        let skills = r.array::<5>()?;
        let mut xp = [0u16; 5];
        for s in &mut xp {
            *s = u16::from_le_bytes(r.array()?);
        }
        let mut needs = [0u16; 4];
        for s in &mut needs {
            *s = u16::from_le_bytes(r.array()?);
        }
        let [mood, health] = r.array::<2>()?;
        let ability_cd = u16::from_le_bytes(r.array()?);
        let work_priorities = r.array::<5>()?;
        let mut inventory = [0u16; 7];
        for s in &mut inventory {
            *s = u16::from_le_bytes(r.array()?);
        }
        let active_slot = r.array::<1>()?[0];
        let carrying = match r.array::<1>()?[0] {
            0 => None,
            1 => Some((
                ItemKind::from_u8(r.array::<1>()?[0]).ok_or_else(|| malformed("carry"))?,
                u16::from_le_bytes(r.array()?),
            )),
            _ => return Err(malformed("carry tag")),
        };
        let job = decode_job(&mut r)?;
        let job_progress = u16::from_le_bytes(r.array()?);
        let rel_n = usize::from(r.array::<1>()?[0]);
        let mut relationships = Vec::with_capacity(rel_n);
        for _ in 0..rel_n {
            relationships.push((u64::from_le_bytes(r.array()?), r.array::<1>()?[0] as i8));
        }
        let name = core::str::from_utf8(r.payload()?)
            .map_err(|_| malformed("pawn utf8"))?
            .to_owned();
        let last_tick = u64::from_le_bytes(r.array()?);
        r.end()?;
        Ok(Self {
            pos,
            facing,
            action,
            is_hero: hero != 0,
            calling,
            skills,
            xp,
            needs,
            mood,
            health,
            ability_cd,
            work_priorities,
            inventory,
            active_slot,
            carrying,
            job,
            job_progress,
            relationships,
            name,
            last_tick,
        })
    }
}
