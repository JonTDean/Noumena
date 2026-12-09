//! Server-side player command injection, embarkation, and authoritative colony snapshot streaming.

pub mod events;
pub mod filter;
pub mod net;
pub mod realm;
pub mod settlement;
pub use events::{EventsSnapshot, UiExtensionDescriptor, inject_event_command, project_events};
pub use filter::attach_cli_multiplayer;
pub use net::{MultiClientHub, add_multiplayer};
pub use realm::{
    FactionsSnapshot, WorldsSnapshot, inject_faction_command, inject_world_command,
    project_factions, project_worlds, snapshot_faction_meta, snapshot_multi_world_meta,
};
pub use settlement::{SettlementSnapshot, inject_settlement_command, project_settlement};

use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_mod_sdk::{ComponentId, schema::PawnCommand};
use noumena_sim::{ModRuntime, ModStorage};
use noumena_world::{WorldConfig, WorldGen};
use serde::{Deserialize, Serialize};

/// Authoritative v0.4 colony records projected from public mod storage for client rendering & HUD.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColonySnapshot {
    pub tick: u64,
    pub pawns: Vec<(u64, Vec<u8>)>,
    pub appearances: Vec<(u64, Vec<u8>)>,
    pub blueprints: Vec<(u64, Vec<u8>)>,
    pub items: Vec<(u64, Vec<u8>)>,
    pub zones: Vec<(u64, Vec<u8>)>,
    pub meta: Option<Vec<u8>>,
}

/// Validates and injects one SDK-encoded [`PawnCommand`] into the current tick's mod event log.
pub fn inject_player_command(world: &mut World, payload: Vec<u8>) -> Result<(), String> {
    PawnCommand::decode(&payload).map_err(|e| format!("invalid player command: {e}"))?;
    noumena_sim::world::modding::session::ensure_base(world)?;
    let packages = world
        .get_resource::<ModRuntime>()
        .ok_or_else(|| "mod runtime unavailable".to_owned())?
        .packages()
        .clone();
    let topic = packages
        .registry()
        .id("noumena.base:player_command")
        .ok_or_else(|| "player_command event topic missing".to_owned())?;
    let mut storage = world.resource_mut::<ModStorage>();
    storage
        .events
        .push_host_event(packages.registry(), topic, payload)
        .map_err(|e| format!("failed to queue player command: {e}"))
}

/// Starts a fresh world centered at `site` and queues founding embark commands on tick 0.
pub fn embark_world(
    world: &mut World,
    seed: u64,
    config: WorldConfig,
    site: IVec3,
    avatar_mode: bool,
    founders: Vec<Vec<u8>>,
) -> Result<(), String> {
    crate::persistence::new_world(world, seed, config)?;
    let (snapped_site, snapped_founders) = {
        let world_gen = world.resource::<WorldGen>();
        let clamp_xy = |x: i32, y: i32| {
            let max_x = (world_gen.config.width as i32 - 2).max(1);
            let max_y = (world_gen.config.depth as i32 - 2).max(1);
            (x.clamp(1, max_x), y.clamp(1, max_y))
        };
        let (sx, sy) = clamp_xy(site.x, site.y);
        let snapped_site = IVec3::new(sx, sy, world_gen.surface_level(sx, sy));
        let snapped_founders: Vec<Vec<u8>> = founders
            .into_iter()
            .map(|blob| match PawnCommand::decode(&blob) {
                Ok(PawnCommand::EmbarkFounder {
                    mut pos,
                    calling,
                    is_hero,
                    skills,
                    name,
                    appearance_blob,
                }) => {
                    let (fx, fy) = clamp_xy(pos.x, pos.y);
                    pos.x = fx;
                    pos.y = fy;
                    pos.z = world_gen.surface_level(fx, fy);
                    PawnCommand::EmbarkFounder {
                        pos,
                        calling,
                        is_hero,
                        skills,
                        name,
                        appearance_blob,
                    }
                    .encode()
                }
                _ => blob,
            })
            .collect();
        (snapped_site, snapped_founders)
    };
    world.insert_resource(crate::persistence::CameraAnchor(Some(snapped_site)));
    for blob in snapped_founders {
        inject_player_command(world, blob)?;
    }
    let mode_cmd = PawnCommand::SetControlMode {
        avatar_mode,
        avatar_entity: 0,
    }
    .encode();
    inject_player_command(world, mode_cmd)?;
    Ok(())
}

/// Projects live public mod components into a [`ColonySnapshot`] for the client.
#[must_use]
pub fn project_colony(world: &World) -> Option<ColonySnapshot> {
    let runtime = world.get_resource::<ModRuntime>()?;
    let storage = world.get_resource::<ModStorage>()?;
    let reg = runtime.packages().registry();
    let collect = |name: &str| -> Vec<(u64, Vec<u8>)> {
        let Some(id) = reg.id(name) else {
            return Vec::new();
        };
        storage
            .components
            .records(ComponentId(id))
            .map(|(eid, bytes)| (eid.get(), bytes.to_vec()))
            .collect()
    };
    let pawns = collect("noumena.base:pawn");
    let appearances = collect("noumena.base:pawn_appearance");
    let blueprints = collect("noumena.base:blueprint");
    let items = collect("noumena.base:item_stack");
    let zones = collect("noumena.base:zone");
    let meta = collect("noumena.base:colony_meta")
        .into_iter()
        .next()
        .map(|(_, b)| b);
    if pawns.is_empty()
        && blueprints.is_empty()
        && items.is_empty()
        && zones.is_empty()
        && meta.is_none()
    {
        return None;
    }
    Some(ColonySnapshot {
        tick: world.resource::<SimTick>().get(),
        pawns,
        appearances,
        blueprints,
        items,
        zones,
        meta,
    })
}
