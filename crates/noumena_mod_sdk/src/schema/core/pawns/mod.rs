//! Public v0.4 pawn, work, order, and player-command schemas shared by host and mods.

mod decode;
mod encode;
mod enums;

pub use enums::{Facing, HeroAbilityKind, ItemKind, PawnAction, StructureKind, WorkKind, ZoneKind};

use crate::Coord;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TacticalOrder {
    Move(Coord),
    Stop,
    Hold,
    AttackMove(Coord),
    Patrol(Coord),
    Gather(Coord),
    Build(Coord, StructureKind),
    Rally(Coord),
    HeroAbility(HeroAbilityKind, Coord),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesignationKind {
    Mine,
    Harvest,
    Build(StructureKind),
    Zone(ZoneKind),
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PawnCommand {
    EmbarkFounder {
        pos: Coord,
        calling: u8,
        is_hero: bool,
        skills: [u8; 5],
        name: String,
        appearance_blob: Vec<u8>,
    },
    SetControlMode {
        avatar_mode: bool,
        avatar_entity: u64,
    },
    AvatarMove {
        entity: u64,
        dx: i8,
        dy: i8,
        dz: i8,
        sprint: bool,
    },
    AvatarToolUse {
        entity: u64,
        slot: u8,
        target: Coord,
    },
    AvatarHandCraft {
        entity: u64,
        item: ItemKind,
    },
    UnitOrder {
        entity: u64,
        order: TacticalOrder,
    },
    Designate {
        kind: DesignationKind,
        min: Coord,
        max: Coord,
    },
    SetWorkPriority {
        entity: u64,
        work: WorkKind,
        priority: u8,
    },
    CustomJob {
        entity: u64,
        job_kind: u16,
        target: Coord,
    },
}
