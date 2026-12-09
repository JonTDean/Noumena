//! Binary encoder (`NP01`) for [`PawnCommand`].

use super::{DesignationKind, PawnCommand, TacticalOrder};
use crate::Coord;

pub(super) const MAGIC: &[u8; 4] = b"NP01";

impl PawnCommand {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(48);
        out.extend_from_slice(MAGIC);
        match self {
            Self::EmbarkFounder {
                pos,
                calling,
                is_hero,
                skills,
                name,
                appearance_blob,
            } => {
                out.push(1);
                put_coord(&mut out, *pos);
                out.extend_from_slice(&[*calling, u8::from(*is_hero)]);
                out.extend_from_slice(skills);
                put_bytes(&mut out, name.as_bytes());
                put_bytes(&mut out, appearance_blob);
            }
            Self::SetControlMode {
                avatar_mode,
                avatar_entity,
            } => {
                out.extend_from_slice(&[2, u8::from(*avatar_mode)]);
                out.extend_from_slice(&avatar_entity.to_le_bytes());
            }
            Self::AvatarMove {
                entity,
                dx,
                dy,
                dz,
                sprint,
            } => {
                out.push(3);
                out.extend_from_slice(&entity.to_le_bytes());
                out.extend_from_slice(&[*dx as u8, *dy as u8, *dz as u8, u8::from(*sprint)]);
            }
            Self::AvatarToolUse {
                entity,
                slot,
                target,
            } => {
                out.push(4);
                out.extend_from_slice(&entity.to_le_bytes());
                out.push(*slot);
                put_coord(&mut out, *target);
            }
            Self::AvatarHandCraft { entity, item } => {
                out.push(5);
                out.extend_from_slice(&entity.to_le_bytes());
                out.push(*item as u8);
            }
            Self::UnitOrder { entity, order } => {
                out.push(6);
                out.extend_from_slice(&entity.to_le_bytes());
                encode_order(&mut out, *order);
            }
            Self::Designate { kind, min, max } => {
                out.push(7);
                encode_designation(&mut out, *kind);
                put_coord(&mut out, *min);
                put_coord(&mut out, *max);
            }
            Self::SetWorkPriority {
                entity,
                work,
                priority,
            } => {
                out.push(8);
                out.extend_from_slice(&entity.to_le_bytes());
                out.extend_from_slice(&[*work as u8, *priority]);
            }
            Self::CustomJob {
                entity,
                job_kind,
                target,
            } => {
                out.push(9);
                out.extend_from_slice(&entity.to_le_bytes());
                out.extend_from_slice(&job_kind.to_le_bytes());
                put_coord(&mut out, *target);
            }
        }
        out
    }
}

fn put_coord(out: &mut Vec<u8>, c: Coord) {
    out.extend_from_slice(&c.x.to_le_bytes());
    out.extend_from_slice(&c.y.to_le_bytes());
    out.extend_from_slice(&c.z.to_le_bytes());
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn encode_order(out: &mut Vec<u8>, order: TacticalOrder) {
    match order {
        TacticalOrder::Move(c) => {
            out.push(0);
            put_coord(out, c);
        }
        TacticalOrder::Stop => out.push(1),
        TacticalOrder::Hold => out.push(2),
        TacticalOrder::AttackMove(c) => {
            out.push(3);
            put_coord(out, c);
        }
        TacticalOrder::Patrol(c) => {
            out.push(4);
            put_coord(out, c);
        }
        TacticalOrder::Gather(c) => {
            out.push(5);
            put_coord(out, c);
        }
        TacticalOrder::Build(c, s) => {
            out.push(6);
            put_coord(out, c);
            out.push(s as u8);
        }
        TacticalOrder::Rally(c) => {
            out.push(7);
            put_coord(out, c);
        }
        TacticalOrder::HeroAbility(a, c) => {
            out.push(8);
            out.push(a as u8);
            put_coord(out, c);
        }
    }
}

fn encode_designation(out: &mut Vec<u8>, kind: DesignationKind) {
    match kind {
        DesignationKind::Mine => out.push(0),
        DesignationKind::Harvest => out.push(1),
        DesignationKind::Build(s) => out.extend_from_slice(&[2, s as u8]),
        DesignationKind::Zone(z) => out.extend_from_slice(&[3, z as u8]),
        DesignationKind::Cancel => out.push(4),
    }
}
