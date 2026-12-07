//! Player command ingestion (`noumena.base:player_command`) and dual-mode dispatch.

pub mod avatar;
mod designate;
pub mod tactical;

use crate::pawns::{
    PawnsCatalog,
    jobs::reserve::release_owner_leases,
    state::{
        PawnRecord,
        embark::{PendingFounder, spawn_founders},
        world_objects::{BlueprintRecord, ColonyMetaRecord},
    },
};
use designate::apply_designation;
use noumena_mod_sdk::{EntityId, Host, HostResult, guest::EventQuery, schema::PawnCommand};

pub fn process_commands(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    tick: u64,
    pawns: &mut Vec<(EntityId, PawnRecord)>,
    meta: &mut ColonyMetaRecord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
    items: &mut [(
        EntityId,
        crate::pawns::state::world_objects::ItemStackRecord,
    )],
) -> HostResult<()> {
    let Some(prev_tick) = tick.checked_sub(1) else {
        return Ok(());
    };
    let mut after = 0u32;
    let mut pending_founders = Vec::new();
    let mut deferred = Vec::new();
    while let Ok(events) = host.events(EventQuery {
        tick: prev_tick,
        topic: Some(cat.player_command_topic),
        after,
        limit: 1024,
    }) {
        if events.is_empty() {
            break;
        }
        let batch_len = events.len();
        for ev in events {
            after = ev.sequence;
            let Ok(cmd) = PawnCommand::decode(&ev.payload) else {
                continue;
            };
            if let PawnCommand::EmbarkFounder {
                pos,
                calling,
                is_hero,
                skills,
                name,
                appearance_blob,
            } = cmd
            {
                pending_founders.push(PendingFounder {
                    pos,
                    calling,
                    is_hero,
                    skills,
                    name,
                    appearance_blob,
                });
            } else {
                deferred.push(cmd);
            }
        }
        if batch_len < 1024 {
            break;
        }
    }
    if !pending_founders.is_empty() {
        spawn_founders(host, cat, meta, pawns, pending_founders, tick)?;
    }
    for cmd in deferred {
        apply_one(host, cat, tick, cmd, pawns, meta, blueprints, items)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn apply_one(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    tick: u64,
    cmd: PawnCommand,
    pawns: &mut [(EntityId, PawnRecord)],
    meta: &mut ColonyMetaRecord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
    items: &mut [(
        EntityId,
        crate::pawns::state::world_objects::ItemStackRecord,
    )],
) -> HostResult<()> {
    match cmd {
        PawnCommand::EmbarkFounder { .. } => {}
        PawnCommand::SetControlMode {
            avatar_mode,
            avatar_entity,
        } => {
            meta.avatar_mode = avatar_mode;
            if avatar_entity > 0 {
                meta.avatar_entity = avatar_entity;
            }
            if avatar_mode && meta.avatar_entity > 0 {
                release_owner_leases(meta.avatar_entity, meta, blueprints, items);
                if let Some((_, p)) = pawns
                    .iter_mut()
                    .find(|(id, _)| id.get() == meta.avatar_entity)
                {
                    p.job = None;
                }
            }
        }
        PawnCommand::AvatarMove {
            entity,
            dx,
            dy,
            dz,
            sprint,
        } => {
            release_owner_leases(entity, meta, blueprints, items);
            if let Some((_, p)) = pawns.iter_mut().find(|(id, _)| id.get() == entity) {
                avatar::apply_move(host, p, dx, dy, dz, sprint)?;
            }
        }
        PawnCommand::AvatarToolUse {
            entity,
            slot,
            target,
        } => {
            release_owner_leases(entity, meta, blueprints, items);
            if let Some((_, p)) = pawns.iter_mut().find(|(id, _)| id.get() == entity) {
                avatar::apply_tool_use(host, cat, p, slot, target, blueprints)?;
            }
        }
        PawnCommand::AvatarHandCraft { entity, item } => {
            if let Some((_, p)) = pawns.iter_mut().find(|(id, _)| id.get() == entity) {
                avatar::apply_hand_craft(p, item);
            }
        }
        PawnCommand::UnitOrder { entity, order } => {
            release_owner_leases(entity, meta, blueprints, items);
            tactical::apply_order(host, cat, entity, order, pawns, meta, blueprints, tick)?;
        }
        PawnCommand::Designate { kind, min, max } => {
            apply_designation(host, cat, kind, min, max, meta, blueprints)?;
        }
        PawnCommand::SetWorkPriority {
            entity,
            work,
            priority,
        } => {
            if let Some((_, p)) = pawns.iter_mut().find(|(id, _)| id.get() == entity) {
                p.work_priorities[work as usize] = priority.min(4);
            }
        }
        PawnCommand::CustomJob {
            entity,
            job_kind,
            target,
        } => {
            release_owner_leases(entity, meta, blueprints, items);
            if let Some((_, p)) = pawns.iter_mut().find(|(id, _)| id.get() == entity) {
                p.job = Some(crate::pawns::state::ActiveJob::Custom(job_kind, target));
                p.job_progress = 0;
            }
        }
    }
    Ok(())
}
