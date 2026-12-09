//! Binary reader and active-job wire codec helpers for base pawn state records.

mod meta;
mod pawn;

use super::ActiveJob;
use noumena_mod_sdk::{
    Coord, FaultCode, HostError, HostResult,
    schema::{ItemKind, StructureKind},
};

pub(crate) struct BinReader<'a>(pub &'a [u8]);

impl<'a> BinReader<'a> {
    pub fn frame(bytes: &'a [u8], magic: &[u8; 4]) -> HostResult<Self> {
        let rest = bytes
            .strip_prefix(magic)
            .ok_or_else(|| malformed("bad magic"))?;
        Ok(Self(rest))
    }

    pub fn array<const N: usize>(&mut self) -> HostResult<[u8; N]> {
        let (head, tail) = self.0.split_at_checked(N).ok_or_else(|| malformed("eof"))?;
        self.0 = tail;
        Ok(head.try_into().expect("slice len N"))
    }

    pub fn u32(&mut self) -> HostResult<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub fn coord(&mut self) -> HostResult<Coord> {
        Ok(Coord {
            x: i32::from_le_bytes(self.array()?),
            y: i32::from_le_bytes(self.array()?),
            z: i32::from_le_bytes(self.array()?),
        })
    }

    pub fn payload(&mut self) -> HostResult<&'a [u8]> {
        let len = self.u32()? as usize;
        let (head, tail) = self
            .0
            .split_at_checked(len)
            .ok_or_else(|| malformed("payload eof"))?;
        self.0 = tail;
        Ok(head)
    }

    pub fn end(&self) -> HostResult<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(malformed("trailing bytes"))
        }
    }
}

pub(crate) fn malformed(msg: &str) -> HostError {
    HostError::new(FaultCode::Malformed, msg)
}

pub fn put_coord(out: &mut Vec<u8>, c: Coord) {
    out.extend_from_slice(&c.x.to_le_bytes());
    out.extend_from_slice(&c.y.to_le_bytes());
    out.extend_from_slice(&c.z.to_le_bytes());
}

pub(super) fn encode_job(out: &mut Vec<u8>, job: Option<ActiveJob>) {
    match job {
        None => out.push(0),
        Some(ActiveJob::OrderMove(c)) => {
            out.push(1);
            put_coord(out, c);
        }
        Some(ActiveJob::OrderHold) => out.push(2),
        Some(ActiveJob::OrderPatrol(a, b)) => {
            out.push(3);
            put_coord(out, a);
            put_coord(out, b);
        }
        Some(ActiveJob::OrderGather(c)) => {
            out.push(4);
            put_coord(out, c);
        }
        Some(ActiveJob::OrderBuild(c, s)) => {
            out.push(5);
            put_coord(out, c);
            out.push(s as u8);
        }
        Some(ActiveJob::Mine(c)) => {
            out.push(6);
            put_coord(out, c);
        }
        Some(ActiveJob::Harvest(c)) => {
            out.push(7);
            put_coord(out, c);
        }
        Some(ActiveJob::BuildBlueprint(id, c)) => {
            out.push(8);
            out.extend_from_slice(&id.to_le_bytes());
            put_coord(out, c);
        }
        Some(ActiveJob::HaulItem(id, src, dst)) => {
            out.push(9);
            out.extend_from_slice(&id.to_le_bytes());
            put_coord(out, src);
            put_coord(out, dst);
        }
        Some(ActiveJob::Craft(c, k)) => {
            out.push(10);
            put_coord(out, c);
            out.push(k as u8);
        }
        Some(ActiveJob::Rest) => out.push(11),
        Some(ActiveJob::Eat) => out.push(12),
        Some(ActiveJob::Custom(k, c)) => {
            out.push(13);
            out.extend_from_slice(&k.to_le_bytes());
            put_coord(out, c);
        }
    }
}

pub(super) fn decode_job(r: &mut BinReader<'_>) -> HostResult<Option<ActiveJob>> {
    Ok(match r.array::<1>()?[0] {
        0 => None,
        1 => Some(ActiveJob::OrderMove(r.coord()?)),
        2 => Some(ActiveJob::OrderHold),
        3 => Some(ActiveJob::OrderPatrol(r.coord()?, r.coord()?)),
        4 => Some(ActiveJob::OrderGather(r.coord()?)),
        5 => Some(ActiveJob::OrderBuild(
            r.coord()?,
            StructureKind::from_u8(r.array::<1>()?[0]).ok_or_else(|| malformed("struct"))?,
        )),
        6 => Some(ActiveJob::Mine(r.coord()?)),
        7 => Some(ActiveJob::Harvest(r.coord()?)),
        8 => Some(ActiveJob::BuildBlueprint(
            u64::from_le_bytes(r.array()?),
            r.coord()?,
        )),
        9 => Some(ActiveJob::HaulItem(
            u64::from_le_bytes(r.array()?),
            r.coord()?,
            r.coord()?,
        )),
        10 => Some(ActiveJob::Craft(
            r.coord()?,
            ItemKind::from_u8(r.array::<1>()?[0]).ok_or_else(|| malformed("craft item"))?,
        )),
        11 => Some(ActiveJob::Rest),
        12 => Some(ActiveJob::Eat),
        13 => Some(ActiveJob::Custom(
            u16::from_le_bytes(r.array()?),
            r.coord()?,
        )),
        _ => return Err(malformed("job tag")),
    })
}
