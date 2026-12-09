//! Multi-client TCP server hub: per-client interest management, faction ownership, and resync.

use super::filter::{ClientSlot, command_target_entity, push_filtered_updates};
use super::{project_colony, project_events};
use crate::protocol::{ClientMessage, ServerMessage, handler, stream::Stream};
use bevy_app::{App, PostUpdate, Update};
use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_mod_sdk::schema::PawnCommand;
use noumena_net::{
    BandwidthStats, FactionId, FactionOwnership, NetServer, PlayerId, ServerEvent, ViewBounds,
    transport::NetServerConfig,
};
use noumena_sim::SimUpdateSet;
use std::{
    collections::{BTreeMap, VecDeque},
    io,
    net::SocketAddr,
    sync::mpsc,
};

/// Authoritative v0.6 multi-client network hub hosted inside a [`bevy_app::App`].
#[derive(Resource)]
pub struct MultiClientHub {
    net: NetServer,
    ownership: FactionOwnership,
    pending_factions: VecDeque<FactionId>,
    clients: BTreeMap<PlayerId, ClientSlot>,
}

impl MultiClientHub {
    pub fn bind(config: NetServerConfig) -> io::Result<Self> {
        let mode = config.faction_mode;
        Ok(Self {
            net: NetServer::bind(config)?,
            ownership: FactionOwnership::new(mode),
            pending_factions: VecDeque::new(),
            clients: BTreeMap::new(),
        })
    }

    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.net.local_addr()
    }
    #[must_use]
    pub fn connected_count(&self) -> usize {
        self.clients.len()
    }
    #[must_use]
    pub fn player_stats(&self, player: PlayerId) -> Option<BandwidthStats> {
        self.net.player_stats(player)
    }

    fn flush_slot(net: &mut NetServer, pid: PlayerId, slot: &mut ClientSlot) {
        for msg in slot.rx.get_mut().into_iter().flat_map(|rx| rx.try_iter()) {
            if let Ok(bytes) = postcard::to_stdvec(&msg) {
                let _ = net.send_to(pid, bytes);
            }
        }
    }
}

/// Attaches the v0.6 multi-client TCP hub to a server [`App`] and returns its bound address.
pub fn add_multiplayer(app: &mut App, config: NetServerConfig) -> io::Result<SocketAddr> {
    let hub = MultiClientHub::bind(config)?;
    let addr = hub.local_addr();
    app.insert_resource(hub)
        .add_systems(Update, poll_multiplayer_inputs.before(SimUpdateSet))
        .add_systems(PostUpdate, stream_multiplayer_outputs);
    Ok(addr)
}

fn poll_multiplayer_inputs(world: &mut World) {
    world.resource_scope(|world, mut hub: Mut<MultiClientHub>| {
        for ev in hub.net.poll() {
            match ev {
                ServerEvent::Joined { session, .. } => {
                    let (tx, rx) = mpsc::channel();
                    handler::announce_world(world, &tx);
                    let pid = session.player_id;
                    let mut slot = ClientSlot {
                        session,
                        bounds: None,
                        stream: Stream::default(),
                        tx,
                        rx: std::sync::Mutex::new(rx),
                        last_colony_hash: 0,
                        last_events_hash: 0,
                    };
                    MultiClientHub::flush_slot(&mut hub.net, pid, &mut slot);
                    hub.clients.insert(pid, slot);
                }
                ServerEvent::Disconnected { player } => {
                    hub.clients.remove(&player);
                }
                ServerEvent::Message { player, payload } => {
                    if let Ok(msg) = postcard::from_bytes::<ClientMessage>(&payload) {
                        handle_client_msg(world, &mut hub, player, msg);
                    }
                }
            }
        }
    });
}

fn handle_client_msg(
    world: &mut World,
    hub: &mut MultiClientHub,
    player: PlayerId,
    msg: ClientMessage,
) {
    let Some(faction) = hub.clients.get(&player).map(|c| c.session.faction_id) else {
        return;
    };
    match msg {
        ClientMessage::ViewRegion { min, max } => {
            if let Some(slot) = hub.clients.get_mut(&player) {
                slot.bounds = Some(ViewBounds::new(min.to_array(), max.to_array()));
                slot.stream.set_view(world, min, max);
                slot.last_colony_hash = 0;
                slot.last_events_hash = 0;
            }
        }
        ClientMessage::PlayerCommand(raw) => {
            if let Ok(cmd) = PawnCommand::decode(&raw) {
                if let Some(tid) = command_target_entity(&cmd)
                    && let Err(reason) = hub.ownership.authorize(faction, tid)
                {
                    send_reject(hub, player, reason);
                    return;
                }
                if matches!(cmd, PawnCommand::EmbarkFounder { .. }) {
                    hub.pending_factions.push_back(faction);
                }
            }
            if let Err(err) = super::inject_player_command(world, raw) {
                send_reject(hub, player, err);
            }
        }
        ClientMessage::EventCommand(raw) => {
            if let Err(err) = super::inject_event_command(world, raw) {
                send_reject(hub, player, err);
            }
        }
        ClientMessage::FactionCommand(raw) => {
            if let Err(err) =
                super::realm::factions::inject_authorized_faction_command(world, faction.0, raw)
            {
                send_reject(hub, player, err);
            }
        }
        ClientMessage::RefreshView => {
            if let Some(slot) = hub.clients.get_mut(&player) {
                slot.stream.reset();
                handler::announce_world(world, &slot.tx);
            }
        }
        other => {
            if let Some(slot) = hub.clients.get(&player) {
                handler::handle(world, &slot.tx, other);
            }
        }
    }
    if let Some(slot) = hub.clients.get_mut(&player) {
        MultiClientHub::flush_slot(&mut hub.net, player, slot);
    }
}

fn send_reject(hub: &mut MultiClientHub, player: PlayerId, reason: String) {
    if let Some(slot) = hub.clients.get_mut(&player) {
        let _ = slot.tx.send(ServerMessage::CommandRejected(reason));
        MultiClientHub::flush_slot(&mut hub.net, player, slot);
    }
}

fn stream_multiplayer_outputs(world: &mut World) {
    let tick = world.resource::<SimTick>().get();
    let full_colony = project_colony(world);
    let full_events = project_events(world);
    world.resource_scope(|world, mut hub: Mut<MultiClientHub>| {
        if let Some(ref col) = full_colony {
            for (eid, _) in &col.pawns {
                if hub.ownership.owner_of(*eid).is_none() {
                    let owner = hub.pending_factions.pop_front().unwrap_or(FactionId(1));
                    hub.ownership.assign(*eid, owner);
                }
            }
        }
        let MultiClientHub { net, clients, .. } = &mut *hub;
        for (&pid, slot) in clients.iter_mut() {
            slot.stream.update(world, &slot.tx);
            if let Some(bounds) = slot.bounds {
                let slices = if tick.is_multiple_of(12) {
                    slot.stream.sent_slices()
                } else {
                    Vec::new()
                };
                push_filtered_updates(
                    &slot.tx,
                    tick,
                    bounds,
                    &slices,
                    full_colony.as_ref(),
                    full_events.as_ref(),
                    &mut slot.last_colony_hash,
                    &mut slot.last_events_hash,
                );
            }
            MultiClientHub::flush_slot(net, pid, slot);
        }
    });
}
