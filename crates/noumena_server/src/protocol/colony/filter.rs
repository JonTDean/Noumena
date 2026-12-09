//! Spatial interest filters, command target extraction, and visible-hash helpers.

use super::{ColonySnapshot, EventsSnapshot};
use crate::protocol::{ServerMessage, stream::Stream};
use noumena_mod_sdk::schema::PawnCommand;
use noumena_net::{
    ModBundle, SessionInfo, ViewBounds, pack_mod_dir, peek_event_pos, peek_record_pos,
    visible_state_hash,
};
use std::{
    path::PathBuf,
    sync::{
        Mutex,
        mpsc::{Receiver, Sender},
    },
};

pub(super) struct ClientSlot {
    pub session: SessionInfo,
    pub bounds: Option<ViewBounds>,
    pub stream: Stream,
    pub tx: Sender<ServerMessage>,
    pub rx: Mutex<Receiver<ServerMessage>>,
    pub last_colony_hash: u64,
    pub last_events_hash: u64,
}

/// Builds server-to-client [`ModBundle`]s for all configured external `--mod` directories.
pub fn pack_external_mods(mod_paths: &[PathBuf]) -> Result<Vec<ModBundle>, String> {
    let mut out = Vec::with_capacity(mod_paths.len());
    for dir in mod_paths {
        let id = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("external.mod")
            .to_owned();
        out.push(pack_mod_dir(id, dir)?);
    }
    Ok(out)
}

/// Builds a [`noumena_net::transport::NetServerConfig`] and attaches the multiplayer hub.
pub fn attach_cli_multiplayer(
    app: &mut bevy_app::App,
    listen_addr: std::net::SocketAddr,
    max_players: usize,
    coop: bool,
    source_url: String,
    mod_paths: &[PathBuf],
) -> Result<std::net::SocketAddr, String> {
    let mod_bundles = pack_external_mods(mod_paths)?;
    let cfg = noumena_net::transport::NetServerConfig {
        listen_addr,
        max_players,
        faction_mode: if coop {
            noumena_net::FactionMode::CoopShared
        } else {
            noumena_net::FactionMode::SeparateColonies
        },
        source_url,
        content_identity: app
            .world()
            .get_resource::<noumena_sim::ModRuntime>()
            .map_or(0, |r| r.packages().content_identity()),
        mod_bundles,
        protocol_version: noumena_net::PROTOCOL_VERSION,
    };
    super::net::add_multiplayer(app, cfg)
        .map_err(|e| format!("cannot listen on {listen_addr}: {e}"))
}

#[must_use]
pub(super) fn filter_colony(col: &ColonySnapshot, bounds: ViewBounds) -> ColonySnapshot {
    let pawns: Vec<(u64, Vec<u8>)> = col
        .pawns
        .iter()
        .filter(|(_, raw)| peek_record_pos(raw).is_some_and(|p| bounds.contains(p)))
        .cloned()
        .collect();
    let ids: Vec<u64> = pawns.iter().map(|(id, _)| *id).collect();
    ColonySnapshot {
        tick: col.tick,
        pawns,
        appearances: col
            .appearances
            .iter()
            .filter(|(id, _)| ids.contains(id))
            .cloned()
            .collect(),
        blueprints: col
            .blueprints
            .iter()
            .filter(|(_, raw)| peek_record_pos(raw).is_some_and(|p| bounds.contains(p)))
            .cloned()
            .collect(),
        items: col
            .items
            .iter()
            .filter(|(_, raw)| peek_record_pos(raw).is_some_and(|p| bounds.contains(p)))
            .cloned()
            .collect(),
        zones: col.zones.clone(),
        meta: col.meta.clone(),
    }
}

#[must_use]
pub(super) fn filter_events(ev: &EventsSnapshot, bounds: ViewBounds) -> EventsSnapshot {
    EventsSnapshot {
        tick: ev.tick,
        events: ev
            .events
            .iter()
            .filter(|(_, raw)| peek_event_pos(raw).is_some_and(|p| bounds.contains(p)))
            .cloned()
            .collect(),
        director: ev.director.clone(),
        ui_extensions: ev.ui_extensions.clone(),
    }
}

#[must_use]
pub(super) fn command_target_entity(cmd: &PawnCommand) -> Option<u64> {
    match cmd {
        PawnCommand::AvatarMove { entity, .. }
        | PawnCommand::AvatarToolUse { entity, .. }
        | PawnCommand::AvatarHandCraft { entity, .. }
        | PawnCommand::UnitOrder { entity, .. }
        | PawnCommand::SetWorkPriority { entity, .. }
        | PawnCommand::CustomJob { entity, .. } => Some(*entity),
        _ => None,
    }
}

#[must_use]
pub(super) fn compute_visible_hash(
    bounds: ViewBounds,
    slices: &[([i32; 3], Vec<u32>)],
    colony: Option<&ColonySnapshot>,
    events: Option<&EventsSnapshot>,
) -> u64 {
    let s_refs: Vec<([i32; 3], &[u32])> = slices.iter().map(|(k, v)| (*k, v.as_slice())).collect();
    let p_refs: Vec<(u64, &[u8])> = colony
        .map(|c| c.pawns.iter().map(|(i, b)| (*i, b.as_slice())).collect())
        .unwrap_or_default();
    let e_refs: Vec<(u64, &[u8])> = events
        .map(|e| e.events.iter().map(|(i, b)| (*i, b.as_slice())).collect())
        .unwrap_or_default();
    visible_state_hash(bounds, &s_refs, &p_refs, &e_refs)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn push_filtered_updates(
    tx: &std::sync::mpsc::Sender<crate::protocol::ServerMessage>,
    tick: u64,
    bounds: ViewBounds,
    slices: &[([i32; 3], Vec<u32>)],
    colony: Option<&ColonySnapshot>,
    events: Option<&EventsSnapshot>,
    last_colony_hash: &mut u64,
    last_events_hash: &mut u64,
) {
    if let Some(col) = colony {
        let f = filter_colony(col, bounds);
        let sig = (&f.pawns, &f.blueprints, &f.items, &f.zones, &f.meta);
        let h = noumena_net::wire::hash_bytes(&postcard::to_stdvec(&sig).unwrap_or_default());
        if h != *last_colony_hash {
            *last_colony_hash = h;
            let _ = tx.send(crate::protocol::ServerMessage::ColonySnapshot(f));
        }
    }
    if let Some(ev) = events {
        let f = filter_events(ev, bounds);
        let sig = (&f.events, &f.director, &f.ui_extensions);
        let h = noumena_net::wire::hash_bytes(&postcard::to_stdvec(&sig).unwrap_or_default());
        if h != *last_events_hash {
            *last_events_hash = h;
            let _ = tx.send(crate::protocol::ServerMessage::EventsSnapshot(f));
        }
    }
    if tick.is_multiple_of(12) {
        let hash = compute_visible_hash(bounds, slices, colony, events);
        let _ = tx.send(crate::protocol::ServerMessage::VisibleHash { tick, hash });
    }
}
