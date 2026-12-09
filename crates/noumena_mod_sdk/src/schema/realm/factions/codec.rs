//! Binary command codec (`NF01`) for v0.9 faction, diplomacy, trade, and combat actions.

use super::{FactionCommand, FactionKind, Stance};
use crate::{Coord, HostError, HostResult};

const CMD_MAGIC: &[u8; 4] = b"NF01";

pub(super) fn bad(m: &'static str) -> HostError {
    HostError::malformed(m)
}

pub(super) fn rd<const N: usize>(b: &[u8], i: &mut usize) -> HostResult<[u8; N]> {
    let s = b
        .get(*i..*i + N)
        .ok_or_else(|| bad("short faction payload"))?;
    *i += N;
    s.try_into().map_err(|_| bad("slice"))
}

pub(super) fn rd_str(b: &[u8], i: &mut usize) -> HostResult<String> {
    let len = usize::from(rd::<1>(b, i)?[0]);
    let s = b.get(*i..*i + len).ok_or_else(|| bad("short str"))?;
    *i += len;
    String::from_utf8(s.to_vec()).map_err(|_| bad("utf8"))
}

pub(super) fn put_str(out: &mut Vec<u8>, s: &str) {
    let bytes = &s.as_bytes()[..s.len().min(48)];
    out.push(bytes.len() as u8);
    out.extend_from_slice(bytes);
}

impl FactionCommand {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(48);
        o.extend_from_slice(CMD_MAGIC);
        match self {
            Self::RegisterFaction {
                faction_id,
                kind,
                name,
            } => {
                o.push(0);
                o.extend_from_slice(&faction_id.to_le_bytes());
                o.push(*kind as u8);
                put_str(&mut o, name);
            }
            Self::DeclareStance {
                from_faction,
                to_faction,
                stance,
            } => {
                o.push(1);
                o.extend_from_slice(&from_faction.to_le_bytes());
                o.extend_from_slice(&to_faction.to_le_bytes());
                o.push(*stance as u8);
            }
            Self::ProposeTrade {
                from_faction,
                to_faction,
                offer_item,
                offer_qty,
                want_item,
                want_qty,
            } => {
                o.push(2);
                o.extend_from_slice(&from_faction.to_le_bytes());
                o.extend_from_slice(&to_faction.to_le_bytes());
                o.push(*offer_item);
                o.extend_from_slice(&offer_qty.to_le_bytes());
                o.push(*want_item);
                o.extend_from_slice(&want_qty.to_le_bytes());
            }
            Self::AcceptTrade {
                actor_faction,
                offer_id,
            } => {
                o.push(3);
                o.extend_from_slice(&actor_faction.to_le_bytes());
                o.extend_from_slice(&offer_id.to_le_bytes());
            }
            Self::RejectTrade {
                actor_faction,
                offer_id,
            } => {
                o.push(4);
                o.extend_from_slice(&actor_faction.to_le_bytes());
                o.extend_from_slice(&offer_id.to_le_bytes());
            }
            Self::DispatchRaid {
                raider_faction,
                target_faction,
                attackers,
                origin,
            } => {
                o.push(5);
                o.extend_from_slice(&raider_faction.to_le_bytes());
                o.extend_from_slice(&target_faction.to_le_bytes());
                o.extend_from_slice(&attackers.to_le_bytes());
                for c in [origin.x, origin.y, origin.z] {
                    o.extend_from_slice(&c.to_le_bytes());
                }
            }
            Self::RallyDefenders { faction_id, target } => {
                o.push(6);
                o.extend_from_slice(&faction_id.to_le_bytes());
                for c in [target.x, target.y, target.z] {
                    o.extend_from_slice(&c.to_le_bytes());
                }
            }
            Self::OrderAttack { faction_id, target } => {
                o.push(7);
                o.extend_from_slice(&faction_id.to_le_bytes());
                for c in [target.x, target.y, target.z] {
                    o.extend_from_slice(&c.to_le_bytes());
                }
            }
        }
        o
    }

    pub fn decode(b: &[u8]) -> HostResult<Self> {
        let mut i = 0;
        if &rd::<4>(b, &mut i)? != CMD_MAGIC {
            return Err(bad("NF01 magic"));
        }
        let tag = rd::<1>(b, &mut i)?[0];
        let cmd = match tag {
            0 => Self::RegisterFaction {
                faction_id: u32::from_le_bytes(rd(b, &mut i)?),
                kind: FactionKind::from_u8(rd::<1>(b, &mut i)?[0]).ok_or_else(|| bad("kind"))?,
                name: rd_str(b, &mut i)?,
            },
            1 => Self::DeclareStance {
                from_faction: u32::from_le_bytes(rd(b, &mut i)?),
                to_faction: u32::from_le_bytes(rd(b, &mut i)?),
                stance: Stance::from_u8(rd::<1>(b, &mut i)?[0]).ok_or_else(|| bad("stance"))?,
            },
            2 => Self::ProposeTrade {
                from_faction: u32::from_le_bytes(rd(b, &mut i)?),
                to_faction: u32::from_le_bytes(rd(b, &mut i)?),
                offer_item: rd::<1>(b, &mut i)?[0],
                offer_qty: u16::from_le_bytes(rd(b, &mut i)?),
                want_item: rd::<1>(b, &mut i)?[0],
                want_qty: u16::from_le_bytes(rd(b, &mut i)?),
            },
            3 => Self::AcceptTrade {
                actor_faction: u32::from_le_bytes(rd(b, &mut i)?),
                offer_id: u64::from_le_bytes(rd(b, &mut i)?),
            },
            4 => Self::RejectTrade {
                actor_faction: u32::from_le_bytes(rd(b, &mut i)?),
                offer_id: u64::from_le_bytes(rd(b, &mut i)?),
            },
            5 => Self::DispatchRaid {
                raider_faction: u32::from_le_bytes(rd(b, &mut i)?),
                target_faction: u32::from_le_bytes(rd(b, &mut i)?),
                attackers: u16::from_le_bytes(rd(b, &mut i)?),
                origin: Coord {
                    x: i32::from_le_bytes(rd(b, &mut i)?),
                    y: i32::from_le_bytes(rd(b, &mut i)?),
                    z: i32::from_le_bytes(rd(b, &mut i)?),
                },
            },
            6 | 7 => {
                let faction_id = u32::from_le_bytes(rd(b, &mut i)?);
                let target = Coord {
                    x: i32::from_le_bytes(rd(b, &mut i)?),
                    y: i32::from_le_bytes(rd(b, &mut i)?),
                    z: i32::from_le_bytes(rd(b, &mut i)?),
                };
                if tag == 6 {
                    Self::RallyDefenders { faction_id, target }
                } else {
                    Self::OrderAttack { faction_id, target }
                }
            }
            _ => return Err(bad("NF01 tag")),
        };
        if i != b.len() {
            return Err(bad("NF01 trailing"));
        }
        Ok(cmd)
    }
}
