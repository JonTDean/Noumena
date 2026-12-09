//! Binary codecs (`FC01`, `RL01`, `TR01`, `RD01`) for faction, relation, trade, and raid records.

use super::codec::{bad, put_str, rd, rd_str};
use super::{
    FactionGoal, FactionKind, FactionRecord, RaidSummary, RelationRecord, Stance, TradeOffer,
};
use crate::HostResult;

const FAC_MAGIC: &[u8; 4] = b"FC01";
const REL_MAGIC: &[u8; 4] = b"RL01";
const TRD_MAGIC: &[u8; 4] = b"TR01";
const RAD_MAGIC: &[u8; 4] = b"RD01";

impl FactionRecord {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(64);
        o.extend_from_slice(FAC_MAGIC);
        o.extend_from_slice(&self.id.to_le_bytes());
        o.push(self.kind as u8);
        o.push(self.goal as u8);
        for v in [self.wealth, self.territory_tiles, self.power] {
            o.extend_from_slice(&v.to_le_bytes());
        }
        for s in self.stock {
            o.extend_from_slice(&s.to_le_bytes());
        }
        put_str(&mut o, &self.name);
        o
    }

    pub fn decode(b: &[u8]) -> HostResult<Self> {
        let mut i = 0;
        if &rd::<4>(b, &mut i)? != FAC_MAGIC {
            return Err(bad("FC01"));
        }
        let id = u32::from_le_bytes(rd(b, &mut i)?);
        let kind = FactionKind::from_u8(rd::<1>(b, &mut i)?[0]).ok_or_else(|| bad("kind"))?;
        let goal = FactionGoal::from_u8(rd::<1>(b, &mut i)?[0]).ok_or_else(|| bad("goal"))?;
        let wealth = u32::from_le_bytes(rd(b, &mut i)?);
        let territory_tiles = u32::from_le_bytes(rd(b, &mut i)?);
        let power = u32::from_le_bytes(rd(b, &mut i)?);
        let mut stock = [0u16; 7];
        for s in &mut stock {
            *s = u16::from_le_bytes(rd(b, &mut i)?);
        }
        let name = rd_str(b, &mut i)?;
        Ok(Self {
            id,
            kind,
            goal,
            wealth,
            territory_tiles,
            power,
            stock,
            name,
        })
    }
}

impl RelationRecord {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(24);
        o.extend_from_slice(REL_MAGIC);
        o.extend_from_slice(&self.a.to_le_bytes());
        o.extend_from_slice(&self.b.to_le_bytes());
        o.push(self.stance as u8);
        o.extend_from_slice(&self.trust.to_le_bytes());
        o.extend_from_slice(&self.last_changed_tick.to_le_bytes());
        o
    }

    pub fn decode(b: &[u8]) -> HostResult<Self> {
        let mut i = 0;
        if &rd::<4>(b, &mut i)? != REL_MAGIC {
            return Err(bad("RL01"));
        }
        Ok(Self {
            a: u32::from_le_bytes(rd(b, &mut i)?),
            b: u32::from_le_bytes(rd(b, &mut i)?),
            stance: Stance::from_u8(rd::<1>(b, &mut i)?[0]).ok_or_else(|| bad("stance"))?,
            trust: i16::from_le_bytes(rd(b, &mut i)?),
            last_changed_tick: u64::from_le_bytes(rd(b, &mut i)?),
        })
    }
}

impl TradeOffer {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(28);
        o.extend_from_slice(TRD_MAGIC);
        o.extend_from_slice(&self.id.to_le_bytes());
        o.extend_from_slice(&self.from_faction.to_le_bytes());
        o.extend_from_slice(&self.to_faction.to_le_bytes());
        o.push(self.offer_item);
        o.extend_from_slice(&self.offer_qty.to_le_bytes());
        o.push(self.want_item);
        o.extend_from_slice(&self.want_qty.to_le_bytes());
        o.push(self.status);
        o
    }

    pub fn decode(b: &[u8]) -> HostResult<Self> {
        let mut i = 0;
        if &rd::<4>(b, &mut i)? != TRD_MAGIC {
            return Err(bad("TR01"));
        }
        Ok(Self {
            id: u64::from_le_bytes(rd(b, &mut i)?),
            from_faction: u32::from_le_bytes(rd(b, &mut i)?),
            to_faction: u32::from_le_bytes(rd(b, &mut i)?),
            offer_item: rd::<1>(b, &mut i)?[0],
            offer_qty: u16::from_le_bytes(rd(b, &mut i)?),
            want_item: rd::<1>(b, &mut i)?[0],
            want_qty: u16::from_le_bytes(rd(b, &mut i)?),
            status: rd::<1>(b, &mut i)?[0],
        })
    }
}

impl RaidSummary {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(42);
        o.extend_from_slice(RAD_MAGIC);
        o.extend_from_slice(&self.id.to_le_bytes());
        o.extend_from_slice(&self.raider_faction.to_le_bytes());
        o.extend_from_slice(&self.target_faction.to_le_bytes());
        o.extend_from_slice(&self.started_tick.to_le_bytes());
        for v in [
            self.attackers_initial,
            self.attackers_alive,
            self.defenders_alive,
            self.casualties_attackers,
            self.casualties_defenders,
        ] {
            o.extend_from_slice(&v.to_le_bytes());
        }
        o.push(u8::from(self.active));
        o.push(self.outcome);
        o
    }

    pub fn decode(b: &[u8]) -> HostResult<Self> {
        let mut i = 0;
        if &rd::<4>(b, &mut i)? != RAD_MAGIC {
            return Err(bad("RD01"));
        }
        Ok(Self {
            id: u64::from_le_bytes(rd(b, &mut i)?),
            raider_faction: u32::from_le_bytes(rd(b, &mut i)?),
            target_faction: u32::from_le_bytes(rd(b, &mut i)?),
            started_tick: u64::from_le_bytes(rd(b, &mut i)?),
            attackers_initial: u16::from_le_bytes(rd(b, &mut i)?),
            attackers_alive: u16::from_le_bytes(rd(b, &mut i)?),
            defenders_alive: u16::from_le_bytes(rd(b, &mut i)?),
            casualties_attackers: u16::from_le_bytes(rd(b, &mut i)?),
            casualties_defenders: u16::from_le_bytes(rd(b, &mut i)?),
            active: rd::<1>(b, &mut i)?[0] != 0,
            outcome: rd::<1>(b, &mut i)?[0],
        })
    }
}
