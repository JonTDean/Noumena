//! Factorio-style direct Avatar Mode movement, 10-slot toolbelt actions, and hand-crafting.

use super::designate::place_adjacent;
use crate::pawns::{
    PawnsCatalog,
    jobs::work::{
        SHAPE_FLOOR, SHAPE_OPEN, SHAPE_SOLID, SHAPE_STAIRS_BOTH, pack_tile, tile_is_walkable,
        tile_shape,
    },
    state::{
        ActiveJob, PawnRecord,
        world_objects::{BlueprintRecord, ItemStackRecord},
    },
};
use noumena_mod_sdk::{
    Bounds, Coord, EntityId, Host, HostResult,
    abi::Command,
    schema::{Facing, ItemKind, PawnAction, StructureKind, WorkKind},
};

pub fn apply_move(
    host: &mut dyn Host,
    pawn: &mut PawnRecord,
    dx: i8,
    dy: i8,
    dz: i8,
    sprint: bool,
) -> HostResult<()> {
    let (sx, sy, sz) = (
        i32::from(dx.clamp(-1, 1)),
        i32::from(dy.clamp(-1, 1)),
        i32::from(dz.clamp(-1, 1)),
    );
    if sx == 0 && sy == 0 && sz == 0 {
        pawn.action = PawnAction::Idle;
        return Ok(());
    }
    if sx != 0 || sy != 0 {
        pawn.facing = Facing::from_delta(sx, sy);
    }
    let extent = host.world()?.extent;
    let try_zs = if sz == 0 { [0, 1, -1] } else { [sz, 0, 0] };
    for dz_step in try_zs {
        let next = Coord {
            x: pawn.pos.x + sx,
            y: pawn.pos.y + sy,
            z: pawn.pos.z + dz_step,
        };
        if extent.contains(next)
            && let Ok(tiles) = host.terrain(&[next])
            && tiles.first().copied().is_some_and(tile_is_walkable)
        {
            pawn.pos = next;
            pawn.action = if sprint {
                PawnAction::Run
            } else {
                PawnAction::Walk
            };
            pawn.job = None;
            break;
        }
    }
    Ok(())
}

pub fn apply_tool_use(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    pawn: &mut PawnRecord,
    slot: u8,
    raw_target: Coord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
) -> HostResult<()> {
    if slot == 250 {
        if pawn.inventory[ItemKind::Rations as usize] > 0 {
            pawn.inventory[ItemKind::Rations as usize] -= 1;
            pawn.needs[0] = pawn.needs[0].saturating_sub(450);
            pawn.health = pawn.health.saturating_add(10).min(100);
            pawn.action = PawnAction::Eat;
        }
        return Ok(());
    }
    pawn.active_slot = slot % 10;
    let extent = host.world()?.extent;
    let target = resolve_surface_target(host, extent, raw_target);
    if !extent.contains(target) {
        return Ok(());
    }
    pawn.facing = Facing::from_delta(target.x - pawn.pos.x, target.y - pawn.pos.y);
    let dist = (target.x - pawn.pos.x).abs()
        + (target.y - pawn.pos.y).abs()
        + (target.z - pawn.pos.z).abs();
    if pawn.active_slot == 9 {
        if target != pawn.pos {
            pawn.job = Some(ActiveJob::OrderMove(target));
            pawn.job_progress = 0;
        } else {
            pawn.needs[1] = pawn.needs[1].saturating_sub(250);
            pawn.action = PawnAction::Sit;
        }
        return Ok(());
    }
    if dist > 1 {
        pawn.job = match pawn.active_slot {
            0 => Some(ActiveJob::OrderGather(target)),
            1 => Some(ActiveJob::Harvest(target)),
            2..=8 => Some(ActiveJob::OrderBuild(
                target,
                slot_structure(pawn.active_slot),
            )),
            _ => Some(ActiveJob::OrderMove(target)),
        };
        pawn.job_progress = 0;
        return Ok(());
    }
    match pawn.active_slot {
        0 => mine_adjacent(host, cat, pawn, target),
        1 => {
            pawn.inventory[ItemKind::Timber as usize] =
                pawn.inventory[ItemKind::Timber as usize].saturating_add(2);
            pawn.inventory[ItemKind::Rations as usize] =
                pawn.inventory[ItemKind::Rations as usize].saturating_add(1);
            pawn.action = PawnAction::Farm;
            pawn.add_xp(WorkKind::Forage, 20);
        }
        2..=8 => place_adjacent(
            host,
            cat,
            pawn,
            slot_structure(pawn.active_slot),
            target,
            blueprints,
        ),
        _ => {}
    }
    Ok(())
}

fn mine_adjacent(host: &mut dyn Host, cat: &PawnsCatalog, pawn: &mut PawnRecord, target: Coord) {
    if let Ok(tiles) = host.terrain(&[target])
        && tiles
            .first()
            .copied()
            .is_some_and(|t| tile_shape(t) == SHAPE_SOLID)
    {
        let shape = if target.z < pawn.pos.z {
            SHAPE_STAIRS_BOTH
        } else {
            SHAPE_FLOOR
        };
        let _ = host.submit(&[Command::Terrain {
            position: target,
            tile: pack_tile(cat.floor_mat, shape),
        }]);
        pawn.inventory[ItemKind::Stone as usize] =
            pawn.inventory[ItemKind::Stone as usize].saturating_add(2);
        let drop = ItemStackRecord {
            pos: target,
            kind: ItemKind::Stone,
            count: 1,
            reserved_by: 0,
            lease_until: 0,
        }
        .encode();
        let _ = host.submit(&[Command::Spawn {
            component: cat.item_stack,
            payload: &drop,
        }]);
        pawn.action = PawnAction::Mine;
        pawn.add_xp(WorkKind::Mining, 25);
    }
}

fn slot_structure(slot: u8) -> StructureKind {
    match slot {
        2 => StructureKind::Wall,
        3 => StructureKind::Floor,
        4 => StructureKind::Track,
        5 => StructureKind::Door,
        6 => StructureKind::Workbench,
        7 => StructureKind::Hearth,
        _ => StructureKind::Chest,
    }
}

fn resolve_surface_target(host: &dyn Host, extent: Bounds, raw: Coord) -> Coord {
    for dz in 0..=4 {
        let probe = Coord {
            x: raw.x,
            y: raw.y,
            z: raw.z - dz,
        };
        if !extent.contains(probe) {
            break;
        }
        if let Ok(tiles) = host.terrain(&[probe])
            && tiles
                .first()
                .copied()
                .is_some_and(|t| tile_shape(t) != SHAPE_OPEN)
        {
            return probe;
        }
    }
    raw
}

pub use super::designate::apply_hand_craft;
