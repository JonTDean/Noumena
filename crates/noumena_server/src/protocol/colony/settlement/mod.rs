//! Server-side v0.5 Living Settlements projection and command injection (`contracts.md` §1).

use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_mod_sdk::ComponentId;
use noumena_sim::{ModRuntime, ModStorage};
use serde::{Deserialize, Serialize};

/// Authoritative v0.5 Living Settlements summary projected to clients for HUD drawers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementSnapshot {
    pub tick: u64,
    pub people_bytes: Option<Vec<u8>>,
    pub places_bytes: Option<Vec<u8>>,
    pub economy_bytes: Option<Vec<u8>>,
}

/// Queues a serialized v0.5 settlement command payload into `noumena.base:settlement_command`.
pub fn inject_settlement_command(world: &mut World, payload: Vec<u8>) -> Result<(), String> {
    if payload.is_empty() || payload.len() > 16_384 {
        return Err("settlement command payload must be 1..=16384 bytes".into());
    }
    noumena_sim::world::modding::session::ensure_base(world)?;
    let packages = world
        .get_resource::<ModRuntime>()
        .ok_or_else(|| "mod runtime unavailable".to_owned())?
        .packages()
        .clone();
    let topic = packages
        .registry()
        .id("noumena.base:settlement_command")
        .ok_or_else(|| "settlement_command event topic missing".to_owned())?;
    let mut storage = world.resource_mut::<ModStorage>();
    storage
        .events
        .push_host_event(packages.registry(), topic, payload)
        .map_err(|e| format!("failed to queue settlement command: {e}"))
}

/// Projects live v0.5 settlement components into a [`SettlementSnapshot`] when populated.
#[must_use]
pub fn project_settlement(world: &World) -> Option<SettlementSnapshot> {
    let runtime = world.get_resource::<ModRuntime>()?;
    let storage = world.get_resource::<ModStorage>()?;
    let reg = runtime.packages().registry();
    let first = |name: &str| -> Option<Vec<u8>> {
        let id = reg.id(name)?;
        storage
            .components
            .records(ComponentId(id))
            .next()
            .map(|(_, b)| b.to_vec())
    };
    let people_bytes = first("noumena.base:settlement_people");
    let places_bytes = first("noumena.base:settlement_places");
    let economy_bytes = first("noumena.base:settlement_economy");
    if people_bytes.is_none() && places_bytes.is_none() && economy_bytes.is_none() {
        return None;
    }
    Some(SettlementSnapshot {
        tick: world.resource::<SimTick>().get(),
        people_bytes,
        places_bytes,
        economy_bytes,
    })
}
