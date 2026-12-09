//! v0.9 Factions, diplomacy, trade, and combat command injection, snapshot projection, and save meta.

use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_mod_sdk::{ComponentId, schema::factions::FactionCommand};
use noumena_save::FactionSaveMeta;
use noumena_sim::{ModRuntime, ModStorage};
use serde::{Deserialize, Serialize};

/// Authoritative v0.9 faction, diplomacy, trade, and raid state projected to clients.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactionsSnapshot {
    pub tick: u64,
    pub state_bytes: Vec<u8>,
}

/// Validates multiplayer faction authority and injects a [`FactionCommand`].
pub fn inject_authorized_faction_command(
    world: &mut World,
    sender_faction: u32,
    payload: Vec<u8>,
) -> Result<(), String> {
    let cmd =
        FactionCommand::decode(&payload).map_err(|e| format!("invalid faction command: {e}"))?;
    if cmd.acting_faction() != sender_faction {
        return Err(format!(
            "faction {sender_faction} cannot act as {}",
            cmd.acting_faction()
        ));
    }
    inject_faction_command(world, payload)
}

/// Validates and injects one `NF01` [`FactionCommand`] into the current tick's event log.
pub fn inject_faction_command(world: &mut World, payload: Vec<u8>) -> Result<(), String> {
    FactionCommand::decode(&payload).map_err(|e| format!("invalid faction command: {e}"))?;
    noumena_sim::world::modding::session::ensure_base(world)?;
    let packages = world
        .get_resource::<ModRuntime>()
        .ok_or_else(|| "mod runtime unavailable".to_owned())?
        .packages()
        .clone();
    let topic = packages
        .registry()
        .id("noumena.base:faction_command")
        .ok_or_else(|| "faction_command event topic missing".to_owned())?;
    let mut storage = world.resource_mut::<ModStorage>();
    storage
        .events
        .push_host_event(packages.registry(), topic, payload)
        .map_err(|e| format!("failed to queue faction command: {e}"))
}

/// Projects live `noumena.base:factions_state` into a [`FactionsSnapshot`] when active.
#[must_use]
pub fn project_factions(world: &World) -> Option<FactionsSnapshot> {
    let runtime = world.get_resource::<ModRuntime>()?;
    let storage = world.get_resource::<ModStorage>()?;
    let id = runtime
        .packages()
        .registry()
        .id("noumena.base:factions_state")?;
    let state_bytes = storage
        .components
        .records(ComponentId(id))
        .next()
        .map(|(_, bytes)| bytes.to_vec())?;
    Some(FactionsSnapshot {
        tick: world.resource::<SimTick>().get(),
        state_bytes,
    })
}

#[derive(Deserialize)]
struct FactionsCountsWire {
    _initialized: bool,
    _next_offer_id: u64,
    _next_raid_id: u64,
    _next_unit_id: u64,
    factions: Vec<Vec<u8>>,
    _relations: Vec<Vec<u8>>,
    _trades: Vec<Vec<u8>>,
    raids: Vec<Vec<u8>>,
}

/// Extracts a Save Format v8 [`FactionSaveMeta`] block from live mod storage.
#[must_use]
pub fn snapshot_faction_meta(world: &World) -> FactionSaveMeta {
    let Some(snap) = project_factions(world) else {
        return FactionSaveMeta::default();
    };
    let (faction_count, active_raids) =
        postcard::from_bytes::<FactionsCountsWire>(&snap.state_bytes)
            .map_or((0, 0), |w| (w.factions.len() as u32, w.raids.len() as u32));
    let state_hash = snap
        .state_bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
    FactionSaveMeta {
        faction_count,
        active_raids,
        state_hash,
        payload: snap.state_bytes,
    }
}
