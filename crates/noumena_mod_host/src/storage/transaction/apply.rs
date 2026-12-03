use super::{TouchEntity, Transaction, stage::check_migration_owner, undo::BatchUndo};
use crate::{
    package::Registry,
    storage::{
        ComponentStore, EventLog,
        events::event_charge,
        table::{charge_for, validate_record},
    },
};
use noumena_mod_sdk::{
    EntityId, FaultCode, HostError, HostResult,
    abi::{
        Command, MAX_CALL_BYTES, MAX_COMMANDS, MAX_ENTITIES, MAX_PACKAGE_COMPONENT_BYTES,
        MAX_SESSION_COMPONENT_BYTES, MAX_TICK_EVENT_BYTES,
    },
    guest::Receipt,
};

/// Whether a transaction adding `delta` to `used` breaks the quota `max`. Only one that adds to
/// a quota can break it: native records may fill a quota past its limit, and mods may still
/// read, and free storage, then.
fn exceeds(used: usize, delta: isize, max: usize) -> bool {
    delta > 0 && used.saturating_add_signed(delta) > max
}

pub(super) fn check_projected(
    store: &ComponentStore,
    events: &EventLog,
    tx: &Transaction,
) -> HostResult<()> {
    if exceeds(store.live_entity_count(), tx.live_delta, MAX_ENTITIES) {
        return Err(HostError::new(FaultCode::Limit, "session entity limit"));
    }
    let session = store.session_bytes();
    if exceeds(session, tx.session_delta, MAX_SESSION_COMPONENT_BYTES) {
        return Err(HostError::new(
            FaultCode::Limit,
            "session component storage bytes",
        ));
    }
    for (pkg, &delta) in &tx.package_deltas {
        if exceeds(store.package_bytes(pkg), delta, MAX_PACKAGE_COMPONENT_BYTES) {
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
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_batch(
        &mut self,
        store: &ComponentStore,
        events: &EventLog,
        registry: &Registry,
        migration_owner: Option<&str>,
        commands: &[Command<'_>],
        undo: &mut BatchUndo,
        admit: &mut impl FnMut(&Command<'_>) -> HostResult<()>,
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
                check_migration_owner(registry, owner, cmd)?;
            }
            admit(&cmd)?;
            match cmd {
                Command::Spawn { component, payload } => {
                    let (owner, _, rec) = validate_record(registry, component, payload)?;
                    let next_id =
                        self.next_last_id.unwrap().checked_add(1).ok_or_else(|| {
                            HostError::new(FaultCode::Limit, "entity IDs exhausted")
                        })?;
                    self.next_last_id = Some(next_id);
                    let entity = EntityId::new(next_id)?;
                    self.stage_put(store, undo, owner, entity, component, rec);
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
                    self.stage_put(store, undo, owner, entity, component, rec);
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
                    self.stage_remove(store, undo, owner, entity, component);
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
                    for cid in self.effective_entity_components(store, entity) {
                        let (owner, _) = registry.component(cid).expect("registered component");
                        self.stage_remove(store, undo, owner, entity, cid);
                    }
                    if let Some((ext_pkg, ext_len)) = store.external_record(entity) {
                        let charge = charge_for(ext_len) as isize;
                        undo.save_package(self, ext_pkg);
                        self.session_delta -= charge;
                        *self.package_deltas.entry(ext_pkg.to_owned()).or_default() -= charge;
                    }
                    if self.is_live(store, entity) {
                        self.live_delta -= 1;
                    }
                    undo.save_entity(self, entity);
                    self.entities.insert(entity, TouchEntity::Despawned);
                }
                Command::Terrain { position, tile } => {
                    undo.save_terrain(self, position);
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
