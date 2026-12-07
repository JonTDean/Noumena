//! Atomic lease-based reservation helpers preventing job deadlocks across ticks.

use crate::pawns::state::{
    ActiveJob, PawnRecord,
    world_objects::{BlueprintRecord, ColonyMetaRecord, ItemStackRecord},
};
use noumena_mod_sdk::EntityId;
use std::collections::BTreeSet;

pub const LEASE_DURATION: u64 = 48;

/// Releases every lease held by `owner` (called on order override, abort, or Avatar takeover).
pub fn release_owner_leases(
    owner: u64,
    meta: &mut ColonyMetaRecord,
    blueprints: &mut [(EntityId, BlueprintRecord)],
    items: &mut [(EntityId, ItemStackRecord)],
) {
    for d in &mut meta.designations {
        if d.reserved_by == owner {
            d.reserved_by = 0;
            d.lease_until = 0;
        }
    }
    for (_, bp) in blueprints.iter_mut() {
        if bp.reserved_by == owner {
            bp.reserved_by = 0;
            bp.lease_until = 0;
        }
    }
    for (_, item) in items.iter_mut() {
        if item.reserved_by == owner {
            item.reserved_by = 0;
            item.lease_until = 0;
        }
    }
}

/// Reclaims expired leases and leases whose owner despawned or switched jobs.
pub fn sweep_leases(
    tick: u64,
    pawns: &[(EntityId, PawnRecord)],
    meta: &mut ColonyMetaRecord,
    blueprints: &mut [(EntityId, BlueprintRecord)],
    items: &mut [(EntityId, ItemStackRecord)],
) {
    let active: BTreeSet<(u64, u8)> = pawns
        .iter()
        .filter_map(|(id, p)| {
            let tag = match p.job? {
                ActiveJob::Mine(_) | ActiveJob::Harvest(_) | ActiveJob::OrderGather(_) => 1,
                ActiveJob::BuildBlueprint(_, _) | ActiveJob::OrderBuild(_, _) => 2,
                ActiveJob::HaulItem(_, _, _) => 3,
                _ => return None,
            };
            Some((id.get(), tag))
        })
        .collect();

    for d in &mut meta.designations {
        if d.reserved_by != 0 && (d.lease_until <= tick || !active.contains(&(d.reserved_by, 1))) {
            d.reserved_by = 0;
            d.lease_until = 0;
        }
    }
    for (_, bp) in blueprints.iter_mut() {
        if bp.reserved_by != 0 && (bp.lease_until <= tick || !active.contains(&(bp.reserved_by, 2)))
        {
            bp.reserved_by = 0;
            bp.lease_until = 0;
        }
    }
    for (_, item) in items.iter_mut() {
        if item.reserved_by != 0
            && (item.lease_until <= tick || !active.contains(&(item.reserved_by, 3)))
        {
            item.reserved_by = 0;
            item.lease_until = 0;
        }
    }
}
