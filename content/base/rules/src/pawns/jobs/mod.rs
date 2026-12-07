//! Scalable incremental job planner engineered for `pawns-1k` at 3x simulation speed.

pub mod reserve;
pub mod tiles;
pub mod work;

use crate::pawns::{
    PawnsCatalog,
    state::{
        ActiveJob, PawnRecord,
        world_objects::{BlueprintRecord, ColonyMetaRecord, ItemStackRecord, ZoneRecord},
    },
};
use noumena_mod_sdk::{
    Coord, EntityId, Host, HostResult,
    abi::{Command, MAX_RECORDS},
    schema::{PawnAction, WorkKind},
};
use reserve::{LEASE_DURATION, sweep_leases};
use std::collections::{HashMap, HashSet};
use tiles::{JobBatch, find_stockpile_tile, job_goal, step_candidates};
use work::step_pawn_job;

const PLAN_BATCH_LIMIT: usize = 64;

#[allow(clippy::too_many_arguments)]
pub fn run_jobs(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    tick: u64,
    pawns: &mut [(EntityId, PawnRecord)],
    meta: &mut ColonyMetaRecord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
    items: &mut Vec<(EntityId, ItemStackRecord)>,
    zones: &[ZoneRecord],
) -> HostResult<()> {
    sweep_leases(tick, pawns, meta, blueprints, items);

    // Staggered round-robin idle-pawn planning keeps per-tick assignment O(batch) at 1,000 pawns.
    let n = pawns.len();
    if n > 0 {
        let start = (tick as usize * PLAN_BATCH_LIMIT) % n;
        let check_count = n.min(PLAN_BATCH_LIMIT);
        for offset in 0..check_count {
            let idx = (start + offset) % n;
            let (eid, pawn) = &mut pawns[idx];
            if pawn.job.is_some() || (meta.avatar_mode && eid.get() == meta.avatar_entity) {
                continue;
            }
            assign_best_job(tick, *eid, pawn, meta, blueprints, items, zones);
        }
    }

    let extent = host.world()?.extent;
    let mut query_set: HashSet<Coord> = HashSet::new();
    for (eid, pawn) in pawns.iter() {
        if meta.avatar_mode && eid.get() == meta.avatar_entity && pawn.job.is_none() {
            continue;
        }
        if let Some(goal) = job_goal(pawn)
            && goal != pawn.pos
        {
            for c in step_candidates(pawn.pos, goal) {
                if c != pawn.pos && extent.contains(c) {
                    query_set.insert(c);
                }
            }
        }
    }
    let mut tiles: HashMap<Coord, u32> = HashMap::with_capacity(query_set.len());
    if !query_set.is_empty() {
        let coords: Vec<Coord> = query_set.into_iter().collect();
        for chunk in coords.chunks(MAX_RECORDS) {
            if let Ok(vals) = host.terrain(chunk) {
                for (&c, &v) in chunk.iter().zip(vals.iter()) {
                    tiles.insert(c, v);
                }
            }
        }
    }

    let mut batch = JobBatch::default();
    for (eid, pawn) in pawns.iter_mut() {
        if meta.avatar_mode && eid.get() == meta.avatar_entity && pawn.job.is_none() {
            continue;
        }
        if pawn.job.is_none() {
            if pawn.action != PawnAction::Idle && pawn.action != PawnAction::Sleep {
                pawn.action = PawnAction::Idle;
            }
            continue;
        }
        step_pawn_job(
            extent, &tiles, cat, tick, *eid, pawn, meta, blueprints, items, &mut batch,
        );
    }

    if !batch.terrain.is_empty() || !batch.despawns.is_empty() {
        let mut cmds: Vec<Command<'_>> =
            Vec::with_capacity(batch.terrain.len() + batch.despawns.len());
        for &(position, tile) in &batch.terrain {
            cmds.push(Command::Terrain { position, tile });
        }
        for &entity in &batch.despawns {
            cmds.push(Command::Despawn { entity });
        }
        let _ = host.submit(&cmds);
    }
    if !batch.spawn_items.is_empty() {
        let encoded: Vec<Vec<u8>> = batch
            .spawn_items
            .iter()
            .map(ItemStackRecord::encode)
            .collect();
        let cmds: Vec<Command<'_>> = encoded
            .iter()
            .map(|payload| Command::Spawn {
                component: cat.item_stack,
                payload,
            })
            .collect();
        if let Ok(r) = host.submit(&cmds) {
            for (&id, stack) in r.spawned.iter().zip(batch.spawn_items) {
                items.push((id, stack));
            }
        }
    }
    Ok(())
}

fn assign_best_job(
    tick: u64,
    eid: EntityId,
    pawn: &mut PawnRecord,
    meta: &mut ColonyMetaRecord,
    blueprints: &mut [(EntityId, BlueprintRecord)],
    items: &mut [(EntityId, ItemStackRecord)],
    zones: &[ZoneRecord],
) {
    let mut order: [(u8, WorkKind); 5] = WorkKind::ALL.map(|w| (pawn.priority(w), w));
    order.sort_by_key(|&(prio, w)| (if prio == 0 { 99 } else { prio }, w as u8));
    for (prio, kind) in order {
        if prio == 0 {
            continue;
        }
        match kind {
            WorkKind::Mining => {
                if let Some(d) = meta
                    .designations
                    .iter_mut()
                    .find(|d| d.kind == 0 && d.reserved_by == 0)
                {
                    d.reserved_by = eid.get();
                    d.lease_until = tick + LEASE_DURATION;
                    pawn.job = Some(ActiveJob::Mine(d.pos));
                    pawn.job_progress = 0;
                    return;
                }
            }
            WorkKind::Build => {
                if let Some((bid, bp)) = blueprints.iter_mut().find(|(_, b)| b.reserved_by == 0) {
                    bp.reserved_by = eid.get();
                    bp.lease_until = tick + LEASE_DURATION;
                    pawn.job = Some(ActiveJob::BuildBlueprint(bid.get(), bp.pos));
                    pawn.job_progress = 0;
                    return;
                }
            }
            WorkKind::Haul => {
                if let Some((iid, item)) = items.iter_mut().find(|(_, it)| it.reserved_by == 0)
                    && let Some(dst) = find_stockpile_tile(zones, item.pos)
                    && dst != item.pos
                {
                    item.reserved_by = eid.get();
                    item.lease_until = tick + LEASE_DURATION;
                    pawn.job = Some(ActiveJob::HaulItem(iid.get(), item.pos, dst));
                    pawn.job_progress = 0;
                    return;
                }
            }
            WorkKind::Forage => {
                if let Some(d) = meta
                    .designations
                    .iter_mut()
                    .find(|d| d.kind == 1 && d.reserved_by == 0)
                {
                    d.reserved_by = eid.get();
                    d.lease_until = tick + LEASE_DURATION;
                    pawn.job = Some(ActiveJob::Harvest(d.pos));
                    pawn.job_progress = 0;
                    return;
                }
            }
            WorkKind::Craft => {}
        }
    }
}
