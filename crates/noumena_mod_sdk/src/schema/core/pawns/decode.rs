//! Binary decoder (`NP01`) for [`PawnCommand`].

use super::{
    DesignationKind, HeroAbilityKind, ItemKind, PawnCommand, StructureKind, TacticalOrder,
    WorkKind, ZoneKind, encode::MAGIC,
};
use crate::{HostError, HostResult, abi::Reader};

impl PawnCommand {
    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = Reader::frame(bytes, MAGIC)?;
        let cmd = match r.array::<1>()?[0] {
            1 => {
                let pos = r.coord()?;
                let [calling, hero] = r.array::<2>()?;
                let skills = r.array::<5>()?;
                let name = core::str::from_utf8(r.payload()?)
                    .map_err(|_| HostError::malformed("invalid founder utf8 name"))?
                    .to_owned();
                let appearance_blob = r.payload()?.to_vec();
                Self::EmbarkFounder {
                    pos,
                    calling,
                    is_hero: hero != 0,
                    skills,
                    name,
                    appearance_blob,
                }
            }
            2 => Self::SetControlMode {
                avatar_mode: r.array::<1>()?[0] != 0,
                avatar_entity: u64::from_le_bytes(r.array()?),
            },
            3 => {
                let entity = u64::from_le_bytes(r.array()?);
                let [dx, dy, dz, sprint] = r.array::<4>()?;
                Self::AvatarMove {
                    entity,
                    dx: dx as i8,
                    dy: dy as i8,
                    dz: dz as i8,
                    sprint: sprint != 0,
                }
            }
            4 => Self::AvatarToolUse {
                entity: u64::from_le_bytes(r.array()?),
                slot: r.array::<1>()?[0],
                target: r.coord()?,
            },
            5 => Self::AvatarHandCraft {
                entity: u64::from_le_bytes(r.array()?),
                item: ItemKind::from_u8(r.array::<1>()?[0])
                    .ok_or_else(|| HostError::malformed("item kind"))?,
            },
            6 => Self::UnitOrder {
                entity: u64::from_le_bytes(r.array()?),
                order: decode_order(&mut r)?,
            },
            7 => Self::Designate {
                kind: decode_designation(&mut r)?,
                min: r.coord()?,
                max: r.coord()?,
            },
            8 => Self::SetWorkPriority {
                entity: u64::from_le_bytes(r.array()?),
                work: WorkKind::from_u8(r.array::<1>()?[0])
                    .ok_or_else(|| HostError::malformed("work kind"))?,
                priority: r.array::<1>()?[0],
            },
            9 => Self::CustomJob {
                entity: u64::from_le_bytes(r.array()?),
                job_kind: u16::from_le_bytes(r.array()?),
                target: r.coord()?,
            },
            _ => return Err(HostError::malformed("pawn command tag")),
        };
        r.end()?;
        Ok(cmd)
    }
}

fn decode_order(r: &mut Reader<'_>) -> HostResult<TacticalOrder> {
    match r.array::<1>()?[0] {
        0 => Ok(TacticalOrder::Move(r.coord()?)),
        1 => Ok(TacticalOrder::Stop),
        2 => Ok(TacticalOrder::Hold),
        3 => Ok(TacticalOrder::AttackMove(r.coord()?)),
        4 => Ok(TacticalOrder::Patrol(r.coord()?)),
        5 => Ok(TacticalOrder::Gather(r.coord()?)),
        6 => Ok(TacticalOrder::Build(
            r.coord()?,
            StructureKind::from_u8(r.array::<1>()?[0])
                .ok_or_else(|| HostError::malformed("structure kind"))?,
        )),
        7 => Ok(TacticalOrder::Rally(r.coord()?)),
        8 => Ok(TacticalOrder::HeroAbility(
            HeroAbilityKind::from_u8(r.array::<1>()?[0])
                .ok_or_else(|| HostError::malformed("hero ability kind"))?,
            r.coord()?,
        )),
        _ => Err(HostError::malformed("tactical order tag")),
    }
}

fn decode_designation(r: &mut Reader<'_>) -> HostResult<DesignationKind> {
    match r.array::<1>()?[0] {
        0 => Ok(DesignationKind::Mine),
        1 => Ok(DesignationKind::Harvest),
        2 => Ok(DesignationKind::Build(
            StructureKind::from_u8(r.array::<1>()?[0])
                .ok_or_else(|| HostError::malformed("designation structure"))?,
        )),
        3 => Ok(DesignationKind::Zone(
            ZoneKind::from_u8(r.array::<1>()?[0])
                .ok_or_else(|| HostError::malformed("designation zone"))?,
        )),
        4 => Ok(DesignationKind::Cancel),
        _ => Err(HostError::malformed("designation tag")),
    }
}
