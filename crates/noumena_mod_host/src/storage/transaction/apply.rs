use super::{TouchEntity, Transaction};
use crate::{
    package::Registry,
    storage::{ComponentStore, EventLog, events::event_charge, table::validate_record},
};
use noumena_mod_sdk::{
    Coord, EntityId, FaultCode, HostError, HostResult,
    abi::{
        Command, MAX_CALL_BYTES, MAX_COMMANDS, MAX_ENTITIES, MAX_PACKAGE_COMPONENT_BYTES,
        MAX_SESSION_COMPONENT_BYTES, MAX_TICK_EVENT_BYTES,
    },
    guest::Receipt,
};

pub(super) fn check_projected(
    store: &ComponentStore,
    events: &EventLog,
    tx: &Transaction,
) -> HostResult<()> {
    let live = (store.live_entity_count() as isize + tx.live_delta) as usize;
    if live > MAX_ENTITIES {
        return Err(HostError::new(FaultCode::Limit, "session entity limit"));
    }
    let session = (store.session_bytes() as isize + tx.session_delta) as usize;
    if session > MAX_SESSION_COMPONENT_BYTES {
        return Err(HostError::new(
            FaultCode::Limit,
            "session component storage bytes",
        ));
    }
    for (pkg, &delta) in &tx.package_deltas {
        let total = (store.package_bytes(pkg) as isize + delta) as usize;
        if total > MAX_PACKAGE_COMPONENT_BYTES {
            return Err(HostError::new(
                FaultCode::Limit,
                format!("package component storage bytes for {pkg}"),
            ));
        }
    }
    if tx.event_bytes_delta > 0
        && events
            .tick_bytes(tx.tick)
            .saturating_add(tx.event_bytes_delta)
            > MAX_TICK_EVENT_BYTES
    {
        return Err(HostError::new(FaultCode::Limit, "tick event bytes"));
    }
    if events.current_len().saturating_add(tx.events.len()) > u32::MAX as usize {
        return Err(HostError::new(FaultCode::Limit, "event sequence overflow"));
    }
    Ok(())
}

impl Transaction {
    pub(super) fn apply_batch(
        &mut self,
        store: &ComponentStore,
        events: &EventLog,
        registry: &Registry,
        migration_owner: Option<&str>,
        commands: &[Command<'_>],
        check_terrain: &mut impl FnMut(Coord, u32) -> HostResult<()>,
    ) -> HostResult<Receipt> {
        let next_count = self
            .command_count
            .checked_add(commands.len())
            .filter(|&n| n <= MAX_COMMANDS)
            .ok_or_else(|| HostError::new(FaultCode::Limit, "transaction command count"))?;
        self.command_count = next_count;
        if self.base_last_id.is_none() {
            self.base_last_id = Some(store.last_entity_id());
            self.next_last_id = Some(store.last_entity_id());
        }
        let mut spawned = Vec::new();
        for &cmd in commands {
            if let Some(owner) = migration_owner {
                let cid = match cmd {
                    Command::Put { component, .. } | Command::Remove { component, .. } => component,
                    _ => {
                        return Err(HostError::new(
                            FaultCode::ReadOnly,
                            "migration may only put or remove owned components",
                        ));
                    }
                };
                let Some((pkg, _)) = registry.component(cid) else {
                    return Err(HostError::new(FaultCode::InvalidId, "unknown component"));
                };
                if pkg != owner {
                    return Err(HostError::new(
                        FaultCode::ReadOnly,
                        "migration cannot modify foreign component schema",
                    ));
                }
            }
            match cmd {
                Command::Spawn { component, payload } => {
                    let (owner, _, rec) = validate_record(registry, component, payload)?;
                    let next_id =
                        self.next_last_id.unwrap().checked_add(1).ok_or_else(|| {
                            HostError::new(FaultCode::Limit, "entity IDs exhausted")
                        })?;
                    self.next_last_id = Some(next_id);
                    let entity = EntityId::new(next_id)?;
                    self.stage_put(store, owner, entity, component, rec);
                    check_projected(store, events, self)?;
                    spawned.push(entity);
                }
                Command::Put {
                    entity,
                    component,
                    payload,
                } => {
                    EntityId::new(entity.get())?;
                    if !self.is_live(store, entity) {
                        return Err(HostError::new(
                            FaultCode::InvalidId,
                            "stale or unknown entity",
                        ));
                    }
                    let (owner, _, rec) = validate_record(registry, component, payload)?;
                    self.stage_put(store, owner, entity, component, rec);
                    check_projected(store, events, self)?;
                }
                Command::Remove { entity, component } => {
                    EntityId::new(entity.get())?;
                    if !self.is_live(store, entity) {
                        return Err(HostError::new(
                            FaultCode::InvalidId,
                            "stale or unknown entity",
                        ));
                    }
                    let Some((owner, _)) = registry.component(component) else {
                        return Err(HostError::new(FaultCode::InvalidId, "unknown component"));
                    };
                    if self.effective_record(store, component, entity).is_none() {
                        return Err(HostError::new(
                            FaultCode::InvalidTransition,
                            "component not present on entity",
                        ));
                    }
                    self.stage_remove(store, owner, entity, component);
                    check_projected(store, events, self)?;
                }
                Command::Despawn { entity } => {
                    EntityId::new(entity.get())?;
                    if !self.is_live(store, entity) {
                        return Err(HostError::new(
                            FaultCode::InvalidId,
                            "stale or unknown entity",
                        ));
                    }
                    let cids = self.effective_entity_components(store, entity);
                    for cid in cids {
                        let (owner, _) = registry.component(cid).expect("registered component");
                        self.stage_remove(store, owner, entity, cid);
                    }
                    if self.is_live(store, entity) {
                        self.live_delta -= 1;
                    }
                    self.entities.insert(entity, TouchEntity::Despawned);
                }
                Command::Terrain { position, tile } => {
                    check_terrain(position, tile)?;
                    self.terrain_edits.push((position, tile));
                    self.terrain_overlay.insert(position, tile);
                }
                Command::Event { topic, payload } => {
                    if !registry.is_event(topic) {
                        return Err(HostError::new(FaultCode::InvalidId, "unknown event topic"));
                    }
                    if payload.len() > MAX_CALL_BYTES {
                        return Err(HostError::new(FaultCode::Limit, "event payload bytes"));
                    }
                    if events.current_tick() != self.tick {
                        return Err(HostError::new(
                            FaultCode::InvalidTransition,
                            "event log tick mismatch",
                        ));
                    }
                    self.event_bytes_delta = self
                        .event_bytes_delta
                        .checked_add(event_charge(payload.len()))
                        .ok_or_else(|| HostError::new(FaultCode::Limit, "tick event bytes"))?;
                    self.events.push((topic, payload.to_vec()));
                    check_projected(store, events, self)?;
                }
            }
        }
        Ok(Receipt { spawned })
    }
}
