//! v0.7 Multi-world command injection, snapshot projection, and Save Format v6 atlas extraction.

use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_mod_sdk::{
    ComponentId,
    schema::worlds::{BackgroundWorldRecord, GateState, decode_world_command, decode_world_record},
};
use noumena_save::{MultiWorldSaveMeta, SavedWorldRecord};
use noumena_sim::{ModRuntime, ModStorage};
use serde::{Deserialize, Serialize};

/// Authoritative v0.7 Gate, discovered words, and multi-world roster projected to clients.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldsSnapshot {
    pub tick: u64,
    pub meta_bytes: Option<Vec<u8>>,
    pub worlds: Vec<(u64, Vec<u8>)>,
}

/// Validates and queues an encoded `NW01` [`noumena_mod_sdk::schema::worlds::WorldCommand`].
pub fn inject_world_command(world: &mut World, payload: Vec<u8>) -> Result<(), String> {
    if decode_world_command(&payload).is_none() {
        return Err("invalid world command payload".into());
    }
    noumena_sim::world::modding::session::ensure_base(world)?;
    let packages = world
        .get_resource::<ModRuntime>()
        .ok_or_else(|| "mod runtime unavailable".to_owned())?
        .packages()
        .clone();
    let topic = packages
        .registry()
        .id("noumena.base:world_command")
        .ok_or_else(|| "world_command event topic missing".to_owned())?;
    let mut storage = world.resource_mut::<ModStorage>();
    storage
        .events
        .push_host_event(packages.registry(), topic, payload)
        .map_err(|e| format!("failed to queue world command: {e}"))
}

/// Projects live multi-world atlas state into a [`WorldsSnapshot`] when active.
#[must_use]
pub fn project_worlds(world: &World) -> Option<WorldsSnapshot> {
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
    let meta_bytes = collect("noumena.base:world_atlas_meta")
        .into_iter()
        .next()
        .map(|(_, b)| b);
    let worlds = collect("noumena.base:background_world");
    if meta_bytes.is_none() && worlds.is_empty() {
        return None;
    }
    Some(WorldsSnapshot {
        tick: world.resource::<SimTick>().get(),
        meta_bytes,
        worlds,
    })
}

#[derive(Deserialize)]
struct AtlasMetaWire {
    gate_state: u8,
    research_progress: u16,
    _build_stone: u32,
    _build_ore: u32,
    focused_world: u32,
    _next_world_id: u32,
    discovered_words: Vec<String>,
}

/// Extracts a Save Format v6 [`MultiWorldSaveMeta`] snapshot from live mod storage.
#[must_use]
pub fn snapshot_multi_world_meta(world: &World) -> MultiWorldSaveMeta {
    let Some(snap) = project_worlds(world) else {
        return MultiWorldSaveMeta::default();
    };
    let mut meta = MultiWorldSaveMeta::default();
    if let Some(raw) = &snap.meta_bytes
        && let Ok(parsed) = postcard::from_bytes::<AtlasMetaWire>(raw)
    {
        meta.focused_world = parsed.focused_world;
        meta.gate_state = parsed.gate_state;
        meta.gate_research = parsed.research_progress;
        meta.discovered_words = parsed.discovered_words;
    } else {
        meta.gate_state = GateState::Unresearched as u8;
    }
    for (_, raw) in snap.worlds {
        if let Some(rec) = decode_world_record(&raw) {
            meta.worlds.push(to_saved_record(rec, raw));
        }
    }
    meta.worlds.sort_by_key(|w| w.world_id);
    meta
}

fn to_saved_record(rec: BackgroundWorldRecord, raw: Vec<u8>) -> SavedWorldRecord {
    SavedWorldRecord {
        world_id: rec.world_id,
        seed: rec.seed,
        words: rec.words,
        tick: rec.last_tick,
        state_hash: rec.state_hash,
        focused: rec.focused,
        background_bytes: raw,
    }
}
