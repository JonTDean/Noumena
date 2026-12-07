//! Batched component query and diff-commit helpers for base pawn/job systems.

use super::{
    PawnsCatalog,
    state::{
        PawnRecord,
        world_objects::{BlueprintRecord, ColonyMetaRecord, ItemStackRecord, ZoneRecord},
    },
};
use crate::location::chunk;
use noumena_mod_sdk::{
    Chunk, ComponentId, Coord, EntityId, Host, HostResult, PlanHost, Query,
    abi::{Command, MAX_RECORDS, Records},
};
use std::collections::BTreeSet;

pub(super) fn plan_footprint(host: &dyn PlanHost, cat: &PawnsCatalog) -> HostResult<Vec<Chunk>> {
    let extent = host.world()?.extent;
    let mut chunk_seeds = BTreeSet::new();
    for (_, bytes) in load_all(host, cat.pawn)? {
        if let Some(pos) = super::peek_pos(&bytes) {
            chunk_seeds.insert(chunk(pos));
        }
    }
    for (_, bytes) in load_all(host, cat.blueprint)? {
        if let Some(pos) = super::peek_pos(&bytes) {
            chunk_seeds.insert(chunk(pos));
        }
    }
    for (_, bytes) in load_all(host, cat.colony_meta)? {
        if let Ok(m) = ColonyMetaRecord::decode(&bytes) {
            for d in &m.designations {
                chunk_seeds.insert(chunk(d.pos));
            }
        }
    }
    let mut chunks = BTreeSet::new();
    for base in chunk_seeds {
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let c = Chunk {
                        x: base.x + dx,
                        y: base.y + dy,
                        z: base.z + dz,
                    };
                    let probe = Coord {
                        x: c.x * 32,
                        y: c.y * 32,
                        z: c.z * 16,
                    };
                    if extent.contains(probe) {
                        chunks.insert(c);
                    }
                }
            }
        }
    }
    Ok(chunks.into_iter().collect())
}

pub(super) fn load_all(
    host: &dyn PlanHost,
    component: ComponentId,
) -> HostResult<Vec<(EntityId, Vec<u8>)>> {
    let mut out = Vec::new();
    let mut after = EntityId::START;
    loop {
        let batch = host.query(Query {
            component,
            after,
            limit: MAX_RECORDS as u32,
            due: None,
            bounds: None,
        })?;
        let records = Records::decode(&batch.bytes)?;
        for rec in records.iter() {
            out.push((rec.entity, rec.payload.to_vec()));
        }
        let Some(next) = batch.next else {
            break;
        };
        after = next;
    }
    Ok(out)
}

pub(super) fn load_pawns(
    host: &dyn PlanHost,
    c: ComponentId,
) -> HostResult<Vec<(EntityId, PawnRecord)>> {
    Ok(load_all(host, c)?
        .into_iter()
        .filter_map(|(id, b)| PawnRecord::decode(&b).ok().map(|p| (id, p)))
        .collect())
}

pub(super) fn load_blueprints(
    host: &dyn PlanHost,
    c: ComponentId,
) -> HostResult<Vec<(EntityId, BlueprintRecord)>> {
    Ok(load_all(host, c)?
        .into_iter()
        .filter_map(|(id, b)| BlueprintRecord::decode(&b).ok().map(|p| (id, p)))
        .collect())
}

pub(super) fn load_items(
    host: &dyn PlanHost,
    c: ComponentId,
) -> HostResult<Vec<(EntityId, ItemStackRecord)>> {
    Ok(load_all(host, c)?
        .into_iter()
        .filter_map(|(id, b)| ItemStackRecord::decode(&b).ok().map(|p| (id, p)))
        .collect())
}

pub(super) fn load_zones(host: &dyn PlanHost, c: ComponentId) -> HostResult<Vec<ZoneRecord>> {
    Ok(load_all(host, c)?
        .into_iter()
        .filter_map(|(_, b)| ZoneRecord::decode(&b).ok())
        .collect())
}

pub(super) fn load_meta(
    host: &dyn PlanHost,
    c: ComponentId,
) -> HostResult<(Option<EntityId>, ColonyMetaRecord)> {
    let mut rows = load_all(host, c)?;
    if let Some((id, bytes)) = rows.pop()
        && let Ok(meta) = ColonyMetaRecord::decode(&bytes)
    {
        return Ok((Some(id), meta));
    }
    Ok((None, ColonyMetaRecord::default()))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn commit_diff(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    meta_id: Option<EntityId>,
    orig_meta: &ColonyMetaRecord,
    meta: &ColonyMetaRecord,
    orig_pawns: &[(EntityId, PawnRecord)],
    pawns: &[(EntityId, PawnRecord)],
    orig_bps: &[(EntityId, BlueprintRecord)],
    blueprints: &[(EntityId, BlueprintRecord)],
    orig_items: &[(EntityId, ItemStackRecord)],
    items: &[(EntityId, ItemStackRecord)],
) -> HostResult<()> {
    let mut encoded: Vec<(ComponentId, Option<EntityId>, Vec<u8>)> = Vec::new();
    if meta_id.is_none()
        && (!pawns.is_empty() || !meta.designations.is_empty() || meta != orig_meta)
    {
        encoded.push((cat.colony_meta, None, meta.encode()));
    } else if let Some(eid) = meta_id
        && meta != orig_meta
    {
        encoded.push((cat.colony_meta, Some(eid), meta.encode()));
    }
    for (i, (id, p)) in pawns.iter().enumerate() {
        if orig_pawns.get(i).is_none_or(|(_, old)| old != p) {
            encoded.push((cat.pawn, Some(*id), p.encode()));
        }
    }
    for (i, (id, bp)) in blueprints.iter().enumerate() {
        if orig_bps
            .get(i)
            .is_none_or(|(oid, old)| oid != id || old != bp)
        {
            encoded.push((cat.blueprint, Some(*id), bp.encode()));
        }
    }
    for (i, (id, it)) in items.iter().enumerate() {
        if orig_items
            .get(i)
            .is_none_or(|(oid, old)| oid != id || old != it)
        {
            encoded.push((cat.item_stack, Some(*id), it.encode()));
        }
    }
    for chunk in encoded.chunks(MAX_RECORDS) {
        let cmds: Vec<Command<'_>> = chunk
            .iter()
            .map(|(comp, eid, payload)| match eid {
                Some(entity) => Command::Put {
                    entity: *entity,
                    component: *comp,
                    payload,
                },
                None => Command::Spawn {
                    component: *comp,
                    payload,
                },
            })
            .collect();
        let _ = host.submit(&cmds)?;
    }
    Ok(())
}
