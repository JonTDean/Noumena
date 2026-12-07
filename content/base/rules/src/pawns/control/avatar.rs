//! Factorio-style direct Avatar Mode movement, 10-slot toolbelt actions, and hand-crafting.

use crate::pawns::{
    PawnsCatalog,
    jobs::work::{
        SHAPE_FLOOR, SHAPE_SOLID, SHAPE_STAIRS_BOTH, pack_tile, structure_tile, tile_is_walkable,
        tile_shape,
    },
    state::{
        PawnRecord,
        world_objects::{BlueprintRecord, ItemStackRecord},
    },
};
use noumena_mod_sdk::{
    Coord, EntityId, Host, HostResult,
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
    let sx = i32::from(dx.clamp(-1, 1));
    let sy = i32::from(dy.clamp(-1, 1));
    let sz = i32::from(dz.clamp(-1, 1));
    if sx == 0 && sy == 0 && sz == 0 {
        pawn.action = PawnAction::Idle;
        return Ok(());
    }
    if sx != 0 || sy != 0 {
        pawn.facing = Facing::from_delta(sx, sy);
    }
    let next = Coord {
        x: pawn.pos.x + sx,
        y: pawn.pos.y + sy,
        z: pawn.pos.z + sz,
    };
    let extent = host.world()?.extent;
    if !extent.contains(next) {
        return Ok(());
    }
    if let Ok(tiles) = host.terrain(&[next])
        && let Some(&tile) = tiles.first()
        && tile_is_walkable(tile)
    {
        pawn.pos = next;
        pawn.action = if sprint {
            PawnAction::Run
        } else {
            PawnAction::Walk
        };
        pawn.job = None;
    }
    Ok(())
}

pub fn apply_tool_use(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    pawn: &mut PawnRecord,
    slot: u8,
    target: Coord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
) -> HostResult<()> {
    pawn.active_slot = slot % 10;
    pawn.facing = Facing::from_delta(target.x - pawn.pos.x, target.y - pawn.pos.y);
    let dist = (target.x - pawn.pos.x).abs()
        + (target.y - pawn.pos.y).abs()
        + (target.z - pawn.pos.z).abs();
    if dist > 3 {
        return Ok(());
    }
    let extent = host.world()?.extent;
    if !extent.contains(target) {
        return Ok(());
    }
    match pawn.active_slot {
        0 => {
            // Pickaxe: mine solid tile into walkable floor (or stairs if targeting z - 1).
            if let Ok(tiles) = host.terrain(&[target])
                && let Some(&t) = tiles.first()
                && tile_shape(t) == SHAPE_SOLID
            {
                let next_shape = if target.z < pawn.pos.z {
                    SHAPE_STAIRS_BOTH
                } else {
                    SHAPE_FLOOR
                };
                let packed = pack_tile(cat.floor_mat, next_shape);
                let _ = host.submit(&[Command::Terrain {
                    position: target,
                    tile: packed,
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
        1 => {
            // Axe / Sickle: harvest/forage timber & rations.
            pawn.inventory[ItemKind::Timber as usize] =
                pawn.inventory[ItemKind::Timber as usize].saturating_add(2);
            pawn.inventory[ItemKind::Rations as usize] =
                pawn.inventory[ItemKind::Rations as usize].saturating_add(1);
            pawn.action = PawnAction::Farm;
            pawn.add_xp(WorkKind::Forage, 20);
        }
        2..=6 => {
            let structure = match pawn.active_slot {
                2 => StructureKind::Wall,
                3 => StructureKind::Floor,
                4 => StructureKind::StairUp,
                5 => StructureKind::StairDown,
                _ => StructureKind::Workbench,
            };
            let cost = if structure == StructureKind::Floor {
                1
            } else {
                2
            };
            if pawn.inventory[ItemKind::Stone as usize] >= cost {
                pawn.inventory[ItemKind::Stone as usize] -= cost;
                let tile = structure_tile(cat, structure);
                let _ = host.submit(&[Command::Terrain {
                    position: target,
                    tile,
                }]);
                pawn.action = PawnAction::Build;
                pawn.add_xp(WorkKind::Build, 25);
            } else {
                let bp = BlueprintRecord::new(target, structure);
                let payload = bp.encode();
                if let Ok(r) = host.submit(&[Command::Spawn {
                    component: cat.blueprint,
                    payload: &payload,
                }]) && let Some(&id) = r.spawned.first()
                {
                    blueprints.push((id, bp));
                }
            }
        }
        7 => {
            // Eat rations directly from toolbelt.
            if pawn.inventory[ItemKind::Rations as usize] > 0 {
                pawn.inventory[ItemKind::Rations as usize] -= 1;
                pawn.needs[0] = pawn.needs[0].saturating_sub(450);
                pawn.health = pawn.health.saturating_add(10).min(100);
                pawn.action = PawnAction::Eat;
            }
        }
        8 => {
            // Place lantern / rest marker.
            pawn.needs[3] = pawn.needs[3].saturating_sub(250);
            pawn.action = PawnAction::Read;
        }
        _ => {
            // Slot 9: Rest / Survey.
            pawn.needs[1] = pawn.needs[1].saturating_sub(250);
            pawn.action = PawnAction::Sit;
        }
    }
    Ok(())
}

pub use super::designate::apply_hand_craft;
