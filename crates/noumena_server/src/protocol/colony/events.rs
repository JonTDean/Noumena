//! Server-side v0.5 event command injection, active event streaming, and mod UI extensions.

use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_mod_sdk::{ComponentId, schema::EventCommand};
use noumena_sim::{ModRuntime, ModStorage};
use serde::{Deserialize, Serialize};

/// Wire description of one mod-registered UI extension sent to clients.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiExtensionDescriptor {
    pub id: String,
    pub provider: String,
    pub surface: String,
    pub title: String,
    pub event_tag: Option<u16>,
    pub overlay_color: Option<[u8; 4]>,
    pub controls: Vec<(String, String, u16)>,
}

/// Authoritative v0.5 world-event snapshot projected from public mod storage.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventsSnapshot {
    pub tick: u64,
    pub events: Vec<(u64, Vec<u8>)>,
    pub director: Option<Vec<u8>>,
    pub ui_extensions: Vec<UiExtensionDescriptor>,
}

/// Validates and injects one SDK-encoded [`EventCommand`] into the current tick's event log.
pub fn inject_event_command(world: &mut World, payload: Vec<u8>) -> Result<(), String> {
    EventCommand::decode(&payload).map_err(|e| format!("invalid event command: {e}"))?;
    noumena_sim::world::modding::session::ensure_base(world)?;
    let packages = world
        .get_resource::<ModRuntime>()
        .ok_or_else(|| "mod runtime unavailable".to_owned())?
        .packages()
        .clone();
    let topic = packages
        .registry()
        .id("noumena.base:event_command")
        .ok_or_else(|| "event_command topic missing".to_owned())?;
    let mut storage = world.resource_mut::<ModStorage>();
    storage
        .events
        .push_host_event(packages.registry(), topic, payload)
        .map_err(|e| format!("failed to queue event command: {e}"))
}

/// Projects live active events, Weaver director state, and registered mod UI extensions.
#[must_use]
pub fn project_events(world: &World) -> Option<EventsSnapshot> {
    let runtime = world.get_resource::<ModRuntime>()?;
    let storage = world.get_resource::<ModStorage>()?;
    let reg = runtime.packages().registry();
    let events: Vec<(u64, Vec<u8>)> = reg
        .id("noumena.base:active_event")
        .map(|id| {
            storage
                .components
                .records(ComponentId(id))
                .map(|(eid, bytes)| (eid.get(), bytes.to_vec()))
                .collect()
        })
        .unwrap_or_default();
    let director = reg.id("noumena.base:event_director").and_then(|id| {
        storage
            .components
            .records(ComponentId(id))
            .next()
            .map(|(_, bytes)| bytes.to_vec())
    });
    let ui_extensions: Vec<UiExtensionDescriptor> = reg
        .ui_extensions()
        .map(|(id, provider, ext)| UiExtensionDescriptor {
            id: id.to_owned(),
            provider: provider.to_owned(),
            surface: format!("{:?}", ext.surface).to_lowercase(),
            title: ext.title.clone(),
            event_tag: ext.event_tag,
            overlay_color: ext.overlay_color,
            controls: ext
                .controls
                .iter()
                .map(|c| (c.id.clone(), c.label.clone(), c.action_code))
                .collect(),
        })
        .collect();
    if events.is_empty() && director.is_none() && ui_extensions.is_empty() {
        return None;
    }
    Some(EventsSnapshot {
        tick: world.resource::<SimTick>().get(),
        events,
        director,
        ui_extensions,
    })
}
