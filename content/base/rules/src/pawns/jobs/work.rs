//! Concrete job execution: multi-level mining, multi-storey construction, hauling, stockpiles.

use crate::pawns::{
    PawnsCatalog,
    jobs::{
        reserve::LEASE_DURATION,
        tiles::{JobBatch, step_toward_cached},
    },
    state::{
        ActiveJob, PawnRecord,
        world_objects::{BlueprintRecord, ColonyMetaRecord, ItemStackRecord},
    },
};
use noumena_mod_sdk::{
    Bounds, Coord, EntityId,
    schema::{ItemKind, PawnAction, WorkKind},
};
use std::collections::HashMap;

pub use super::tiles::{
    SHAPE_FLOOR, SHAPE_OPEN, SHAPE_SOLID, SHAPE_STAIRS_BOTH, SHAPE_STAIRS_DOWN, SHAPE_STAIRS_UP,
    find_stockpile_tile, job_goal, pack_tile, structure_tile, tile_is_walkable, tile_shape,
};

#[allow(clippy::too_many_arguments)]
pub fn step_pawn_job(
    extent: Bounds,
    tiles: &HashMap<Coord, u32>,
    cat: &PawnsCatalog,
    tick: u64,
    entity: EntityId,
    pawn: &mut PawnRecord,
    meta: &mut ColonyMetaRecord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
    items: &mut [(EntityId, ItemStackRecord)],
    batch: &mut JobBatch,
) {
    let Some(job) = pawn.job else {
        if pawn.action != PawnAction::Sleep {
            pawn.action = PawnAction::Idle;
        }
        return;
    };
    match job {
        ActiveJob::OrderMove(goal) => {
            if step_toward_cached(extent, tiles, pawn, goal) {
                pawn.job = None;
                pawn.action = PawnAction::Idle;
            }
        }
        ActiveJob::OrderHold => pawn.action = PawnAction::Idle,
        ActiveJob::OrderPatrol(a, b) => {
            if step_toward_cached(extent, tiles, pawn, b) {
                pawn.job = Some(ActiveJob::OrderPatrol(b, a));
            }
        }
        ActiveJob::Mine(target) | ActiveJob::OrderGather(target) => {
            if manhattan(target, pawn.pos) > 1 {
                let _ = step_toward_cached(extent, tiles, pawn, target);
                if let Some(d) = meta
                    .designations
                    .iter_mut()
                    .find(|d| d.pos == target && d.reserved_by == entity.get())
                {
                    d.lease_until = tick + LEASE_DURATION;
                }
                return;
            }
            pawn.action = PawnAction::Mine;
            pawn.job_progress = pawn
                .job_progress
                .saturating_add(1 + u16::from(pawn.skills[0] / 3));
            if pawn.job_progress >= 4 {
                let shape = if target.z < pawn.pos.z {
                    SHAPE_STAIRS_BOTH
                } else {
                    SHAPE_FLOOR
                };
                if extent.contains(target) {
                    batch
                        .terrain
                        .push((target, pack_tile(cat.floor_mat, shape)));
                }
                batch.spawn_items.push(ItemStackRecord {
                    pos: target,
                    kind: ItemKind::Stone,
                    count: 2,
                    reserved_by: 0,
                    lease_until: 0,
                });
                meta.designations.retain(|d| d.pos != target);
                finish_job(pawn, WorkKind::Mining, 25);
            }
        }
        ActiveJob::Harvest(target) => {
            if (target.x - pawn.pos.x).abs() + (target.y - pawn.pos.y).abs() > 1 {
                let _ = step_toward_cached(extent, tiles, pawn, target);
                return;
            }
            pawn.action = PawnAction::Farm;
            pawn.job_progress = pawn.job_progress.saturating_add(2);
            if pawn.job_progress >= 4 {
                pawn.inventory[ItemKind::Rations as usize] += 2;
                pawn.inventory[ItemKind::Timber as usize] += 2;
                meta.designations.retain(|d| d.pos != target);
                finish_job(pawn, WorkKind::Forage, 20);
            }
        }
        ActiveJob::BuildBlueprint(bp_id, target) => {
            let Some(bi) = blueprints.iter().position(|(id, _)| id.get() == bp_id) else {
                pawn.job = None;
                return;
            };
            if manhattan(target, pawn.pos) > 1 {
                let _ = step_toward_cached(extent, tiles, pawn, target);
                blueprints[bi].1.lease_until = tick + LEASE_DURATION;
                return;
            }
            pawn.action = PawnAction::Build;
            let bp = &mut blueprints[bi].1;
            if bp.delivered < bp.needed {
                let avail = pawn.inventory[ItemKind::Stone as usize];
                let give = (bp.needed - bp.delivered).min(avail).max(1);
                pawn.inventory[ItemKind::Stone as usize] = avail.saturating_sub(give);
                bp.delivered = (bp.delivered + give).min(bp.needed);
            }
            bp.work_done = bp
                .work_done
                .saturating_add(1 + u16::from(pawn.skills[1] / 3));
            bp.lease_until = tick + LEASE_DURATION;
            if bp.work_done >= bp.work_total {
                let structure = bp.structure;
                let bp_eid = blueprints[bi].0;
                if extent.contains(target) {
                    batch.terrain.push((target, structure_tile(cat, structure)));
                }
                if structure.keeps_fixture() {
                    blueprints[bi].1 = BlueprintRecord::completed(target, structure);
                } else {
                    batch.despawns.push(bp_eid);
                    blueprints.remove(bi);
                }
                finish_job(pawn, WorkKind::Build, 30);
            }
        }
        ActiveJob::OrderBuild(target, structure) => {
            if (target.x - pawn.pos.x).abs() + (target.y - pawn.pos.y).abs() > 1 {
                let _ = step_toward_cached(extent, tiles, pawn, target);
                return;
            }
            if extent.contains(target) {
                batch.terrain.push((target, structure_tile(cat, structure)));
            }
            if structure.keeps_fixture() && !blueprints.iter().any(|(_, b)| b.pos == target) {
                batch
                    .spawn_fixtures
                    .push(BlueprintRecord::completed(target, structure));
            }
            finish_job(pawn, WorkKind::Build, 25);
        }
        ActiveJob::HaulItem(item_id, src, dst) => {
            let Some(ii) = items.iter().position(|(id, _)| id.get() == item_id) else {
                pawn.job = None;
                return;
            };
            if pawn.carrying.is_none() {
                if step_toward_cached(extent, tiles, pawn, src) {
                    pawn.carrying = Some((items[ii].1.kind, items[ii].1.count));
                    items[ii].1.lease_until = tick + LEASE_DURATION;
                }
            } else if step_toward_cached(extent, tiles, pawn, dst) {
                let item = &mut items[ii].1;
                (item.pos, item.reserved_by, item.lease_until, pawn.carrying) = (dst, 0, 0, None);
                finish_job(pawn, WorkKind::Haul, 15);
            }
        }
        ActiveJob::Craft(target, kind) => {
            if step_toward_cached(extent, tiles, pawn, target) {
                pawn.inventory[kind as usize] = pawn.inventory[kind as usize].saturating_add(1);
                finish_job(pawn, WorkKind::Craft, 20);
            }
        }
        ActiveJob::Custom(_kind, target) => {
            if step_toward_cached(extent, tiles, pawn, target) {
                pawn.action = PawnAction::Work;
                pawn.job_progress = pawn.job_progress.saturating_add(1);
                if pawn.job_progress >= 3 {
                    meta.custom_jobs_completed = meta.custom_jobs_completed.saturating_add(1);
                    finish_job(pawn, WorkKind::Craft, 10);
                }
            }
        }
        ActiveJob::Rest | ActiveJob::Eat => {}
    }
}

fn manhattan(a: Coord, b: Coord) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs()
}

fn finish_job(pawn: &mut PawnRecord, kind: WorkKind, xp: u16) {
    pawn.add_xp(kind, xp);
    pawn.job = None;
    pawn.job_progress = 0;
    pawn.action = PawnAction::Idle;
}
