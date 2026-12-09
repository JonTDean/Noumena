//! Batched query, event-drain, and diff-commit helpers for the v0.5 event engine.

use super::EventsCatalog;
use noumena_mod_sdk::{
    ComponentId, EntityId, Host, HostResult, PlanHost, Query,
    abi::{Command, MAX_RECORDS, Records},
    guest::EventQuery,
    schema::{ActiveEventRecord, DirectorState, EventCommand},
};

pub(super) fn load_events(
    host: &dyn PlanHost,
    component: ComponentId,
) -> HostResult<Vec<(EntityId, ActiveEventRecord)>> {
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
            if let Ok(ev) = ActiveEventRecord::decode(rec.payload) {
                out.push((rec.entity, ev));
            }
        }
        let Some(next) = batch.next else { break };
        after = next;
    }
    Ok(out)
}

pub(super) fn has_any_pawn(host: &dyn PlanHost, component: ComponentId) -> HostResult<bool> {
    let batch = host.query(Query {
        component,
        after: EntityId::START,
        limit: 1,
        due: None,
        bounds: None,
    })?;
    Ok(Records::decode(&batch.bytes)?.iter().next().is_some())
}

pub(super) fn load_director(
    host: &dyn PlanHost,
    component: ComponentId,
) -> HostResult<(Option<EntityId>, DirectorState)> {
    let batch = host.query(Query {
        component,
        after: EntityId::START,
        limit: 4,
        due: None,
        bounds: None,
    })?;
    let records = Records::decode(&batch.bytes)?;
    if let Some(rec) = records.iter().next()
        && let Ok(dir) = DirectorState::decode(rec.payload)
    {
        return Ok((Some(rec.entity), dir));
    }
    Ok((None, DirectorState::default()))
}

pub(super) fn drain_commands(
    host: &dyn Host,
    topic: u32,
    tick: u64,
) -> HostResult<Vec<EventCommand>> {
    let Some(prev) = tick.checked_sub(1) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    let mut after = 0u32;
    while let Ok(evs) = host.events(EventQuery {
        tick: prev,
        topic: Some(topic),
        after,
        limit: 512,
    }) {
        if evs.is_empty() {
            break;
        }
        let len = evs.len();
        for ev in evs {
            after = ev.sequence;
            if let Ok(cmd) = EventCommand::decode(&ev.payload) {
                out.push(cmd);
            }
        }
        if len < 512 {
            break;
        }
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn commit_changes(
    host: &mut dyn Host,
    cat: &EventsCatalog,
    dir_id: Option<EntityId>,
    orig_dir: &DirectorState,
    dir: &DirectorState,
    updated: &[(EntityId, ActiveEventRecord)],
    spawns: &[ActiveEventRecord],
    despawns: &[EntityId],
) -> HostResult<()> {
    let mut encoded_puts: Vec<(ComponentId, EntityId, Vec<u8>)> = Vec::new();
    let mut encoded_spawns: Vec<(ComponentId, Vec<u8>)> = Vec::new();
    if dir_id.is_none() && (dir != orig_dir || !spawns.is_empty()) {
        encoded_spawns.push((cat.director, dir.encode()));
    } else if let Some(eid) = dir_id
        && dir != orig_dir
    {
        encoded_puts.push((cat.director, eid, dir.encode()));
    }
    for (eid, ev) in updated {
        if !despawns.contains(eid) {
            encoded_puts.push((cat.active_event, *eid, ev.encode()));
        }
    }
    for ev in spawns {
        encoded_spawns.push((cat.active_event, ev.encode()));
    }
    if encoded_puts.is_empty() && encoded_spawns.is_empty() && despawns.is_empty() {
        return Ok(());
    }
    let mut cmds: Vec<Command<'_>> =
        Vec::with_capacity(encoded_puts.len() + encoded_spawns.len() + despawns.len());
    for (comp, eid, payload) in &encoded_puts {
        cmds.push(Command::Put {
            entity: *eid,
            component: *comp,
            payload,
        });
    }
    for (comp, payload) in &encoded_spawns {
        cmds.push(Command::Spawn {
            component: *comp,
            payload,
        });
    }
    for &entity in despawns {
        cmds.push(Command::Despawn { entity });
    }
    for chunk in cmds.chunks(MAX_RECORDS) {
        let _ = host.submit(chunk)?;
    }
    Ok(())
}
