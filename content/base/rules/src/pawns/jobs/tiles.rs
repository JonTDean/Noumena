//! Packed terrain tile, cached movement, and job-batch helpers for base pawn systems.

use crate::pawns::{
    PawnsCatalog,
    state::{
        ActiveJob, PawnRecord,
        world_objects::{BlueprintRecord, ItemStackRecord, ZoneRecord},
    },
};
use noumena_mod_sdk::{
    Bounds, Coord, EntityId,
    schema::{Facing, PawnAction, StructureKind, ZoneKind},
};
use std::collections::HashMap;

pub const SHAPE_SOLID: u8 = 0;
pub const SHAPE_FLOOR: u8 = 1;
pub const SHAPE_OPEN: u8 = 2;
pub const SHAPE_STAIRS_UP: u8 = 7;
pub const SHAPE_STAIRS_DOWN: u8 = 8;
pub const SHAPE_STAIRS_BOTH: u8 = 9;

#[must_use]
pub const fn tile_shape(tile: u32) -> u8 {
    ((tile >> 12) & 0xF) as u8
}

#[must_use]
pub const fn tile_is_walkable(tile: u32) -> bool {
    let shape = tile_shape(tile);
    let liquid_kind = (tile >> 16) & 0x3;
    let liquid_depth = (tile >> 18) & 0x7;
    if liquid_kind == 2 || (liquid_kind == 1 && liquid_depth > 2) {
        return false;
    }
    shape != SHAPE_SOLID && shape != SHAPE_OPEN
}

#[must_use]
pub const fn pack_tile(material: u16, shape: u8) -> u32 {
    (material as u32 & 0xFFF) | ((shape as u32 & 0xF) << 12)
}

#[must_use]
pub const fn structure_tile(cat: &PawnsCatalog, structure: StructureKind) -> u32 {
    match structure {
        StructureKind::Wall => pack_tile(cat.wall_mat, SHAPE_SOLID),
        StructureKind::Floor
        | StructureKind::Cot
        | StructureKind::Workbench
        | StructureKind::Lantern
        | StructureKind::Track
        | StructureKind::Chest
        | StructureKind::Hearth
        | StructureKind::Door => pack_tile(cat.floor_mat, SHAPE_FLOOR),
        StructureKind::StairUp => pack_tile(cat.wall_mat, SHAPE_STAIRS_UP),
        StructureKind::StairDown => pack_tile(cat.wall_mat, SHAPE_STAIRS_DOWN),
    }
}

#[derive(Default)]
pub struct JobBatch {
    pub terrain: Vec<(Coord, u32)>,
    pub spawn_items: Vec<ItemStackRecord>,
    pub spawn_fixtures: Vec<BlueprintRecord>,
    pub despawns: Vec<EntityId>,
}

#[must_use]
pub fn job_goal(pawn: &PawnRecord) -> Option<Coord> {
    match pawn.job? {
        ActiveJob::OrderMove(g)
        | ActiveJob::Mine(g)
        | ActiveJob::OrderGather(g)
        | ActiveJob::Harvest(g)
        | ActiveJob::BuildBlueprint(_, g)
        | ActiveJob::OrderBuild(g, _)
        | ActiveJob::Craft(g, _)
        | ActiveJob::Custom(_, g) => Some(g),
        ActiveJob::OrderPatrol(_, b) => Some(b),
        ActiveJob::HaulItem(_, src, dst) => Some(if pawn.carrying.is_none() { src } else { dst }),
        ActiveJob::OrderHold | ActiveJob::Rest | ActiveJob::Eat => None,
    }
}

#[must_use]
pub fn step_candidates(pos: Coord, goal: Coord) -> [Coord; 6] {
    let (dx, dy, dz) = (
        (goal.x - pos.x).signum(),
        (goal.y - pos.y).signum(),
        (goal.z - pos.z).signum(),
    );
    [
        Coord {
            x: pos.x + dx,
            y: pos.y + dy,
            z: pos.z + dz,
        },
        Coord {
            x: pos.x + dx,
            y: pos.y + dy,
            z: pos.z + 1,
        },
        Coord {
            x: pos.x + dx,
            y: pos.y + dy,
            z: pos.z - 1,
        },
        Coord {
            x: pos.x + dx,
            y: pos.y,
            z: pos.z,
        },
        Coord {
            x: pos.x,
            y: pos.y + dy,
            z: pos.z,
        },
        Coord {
            x: pos.x,
            y: pos.y,
            z: pos.z + dz,
        },
    ]
}

pub fn step_toward_cached(
    extent: Bounds,
    tiles: &HashMap<Coord, u32>,
    pawn: &mut PawnRecord,
    goal: Coord,
) -> bool {
    if pawn.pos == goal {
        return true;
    }
    let (dx, dy, dz) = (
        (goal.x - pawn.pos.x).signum(),
        (goal.y - pawn.pos.y).signum(),
        (goal.z - pawn.pos.z).signum(),
    );
    if dx != 0 || dy != 0 {
        pawn.facing = Facing::from_delta(dx, dy);
    }
    for next in step_candidates(pawn.pos, goal) {
        if next != pawn.pos
            && extent.contains(next)
            && tiles.get(&next).copied().is_some_and(tile_is_walkable)
        {
            pawn.pos = next;
            pawn.action = PawnAction::Walk;
            return pawn.pos == goal;
        }
    }
    pawn.pos = Coord {
        x: pawn.pos.x + dx,
        y: pawn.pos.y + dy,
        z: pawn.pos.z + dz,
    };
    pawn.action = PawnAction::Walk;
    pawn.pos == goal
}

#[must_use]
pub fn find_stockpile_tile(zones: &[ZoneRecord], fallback: Coord) -> Option<Coord> {
    zones
        .iter()
        .find(|z| z.kind == ZoneKind::Stockpile)
        .map(|z| Coord {
            x: fallback.x.clamp(z.min.x, z.max.x),
            y: fallback.y.clamp(z.min.y, z.max.y),
            z: z.min.z,
        })
}
