//! Client-side v0.6 multiplayer session, TCP polling, AGPL §13 source URL, and desync hash.

pub(crate) mod banner;

use bevy::prelude::*;
use noumena_net::{ClientEvent, NetClient, SessionInfo};
use noumena_server::{ClientMessage, ServerMessage};
use std::{net::SocketAddr, time::Duration};

use crate::ServerMessages;

/// Live remote multiplayer session (absent in single-player local-server mode).
#[derive(Resource, Default)]
pub struct RemoteSession {
    client: Option<NetClient>,
    pub info: Option<SessionInfo>,
    pub last_error: Option<String>,
    pub last_visible_hash: Option<(u64, u64)>,
}

impl RemoteSession {
    /// Connects to a dedicated Noumena server, refusing incompatible protocol versions clearly.
    pub fn connect(
        &mut self,
        addr: SocketAddr,
        player_name: impl Into<String>,
        resume_token: Option<u64>,
    ) -> Result<SessionInfo, String> {
        match NetClient::connect(
            addr,
            player_name,
            resume_token,
            Vec::new(),
            Duration::from_secs(3),
        ) {
            Ok(client) => {
                let info = client.session().clone();
                self.info = Some(info.clone());
                self.last_error = None;
                self.client = Some(client);
                Ok(info)
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    pub fn send(&mut self, msg: &ClientMessage) -> Result<(), String> {
        let Some(client) = self.client.as_mut() else {
            return Err("not connected to remote server".into());
        };
        let bytes = postcard::to_stdvec(msg).map_err(|e| e.to_string())?;
        client.send(bytes).map_err(|e| e.to_string())
    }

    pub fn disconnect(&mut self) {
        self.client = None;
    }

    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }
}

pub(crate) fn poll_remote_session(
    mut remote: ResMut<RemoteSession>,
    mut inbox: ResMut<ServerMessages>,
) {
    let Some(client) = remote.client.as_mut() else {
        return;
    };
    let mut dropped = None;
    for ev in client.poll() {
        match ev {
            ClientEvent::Message(raw) => {
                if let Ok(msg) = postcard::from_bytes::<ServerMessage>(&raw) {
                    if let ServerMessage::VisibleHash { tick, hash } = msg {
                        remote.last_visible_hash = Some((tick, hash));
                    }
                    inbox.0.push(msg);
                }
            }
            ClientEvent::Disconnected(why) => {
                dropped = Some(why);
            }
        }
    }
    if let Some(why) = dropped {
        remote.client = None;
        remote.last_error = Some(why);
    }
}
