//! Client-side v0.5 events view and moddable UI extension host (panels, overlays, controls).

pub(crate) mod overlay;
pub(crate) mod panel;
pub(crate) mod realm;
pub(crate) mod settlement;

use bevy::prelude::*;
use noumena_mod_sdk::schema::{ActiveEventRecord, DirectorState};
use noumena_server::{ServerMessage, UiExtensionDescriptor};

use crate::ServerMessages;

/// Live client-side mirror of authoritative v0.5 active events, Weaver state, and UI extensions.
#[derive(Resource, Default, Clone, Debug)]
pub struct EventsView {
    pub tick: u64,
    pub events: Vec<(u64, ActiveEventRecord)>,
    pub director: DirectorState,
    pub ui_extensions: Vec<UiExtensionDescriptor>,
}

pub(crate) fn receive_events_snapshot(messages: Res<ServerMessages>, mut view: ResMut<EventsView>) {
    for msg in &messages.0 {
        match msg {
            ServerMessage::WorldReset { .. } => {
                view.events.clear();
                view.director = DirectorState::default();
            }
            ServerMessage::EventsSnapshot(snap) => {
                view.tick = snap.tick;
                view.events = snap
                    .events
                    .iter()
                    .filter_map(|(id, raw)| ActiveEventRecord::decode(raw).ok().map(|e| (*id, e)))
                    .collect();
                if let Some(raw) = &snap.director
                    && let Ok(dir) = DirectorState::decode(raw)
                {
                    view.director = dir;
                }
                view.ui_extensions = snap.ui_extensions.clone();
            }
            _ => {}
        }
    }
}
