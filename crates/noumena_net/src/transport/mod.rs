//! Non-blocking TCP server & client transport built over `wire::FrameBuffer`.

mod bundle;
mod client;
mod server;

pub use bundle::pack_mod_dir;
pub use client::{ClientEvent, NetClient};
pub use server::NetServer;

use crate::{
    DEFAULT_SOURCE_URL, PROTOCOL_VERSION,
    handshake::{
        FactionId, FactionMode, HandshakeHello, HandshakeReject, HandshakeWelcome, ModBundle,
        PlayerId,
    },
};
use std::net::SocketAddr;

/// Identity and server policy metadata for an admitted multiplayer session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionInfo {
    pub player_id: PlayerId,
    pub faction_id: FactionId,
    pub faction_mode: FactionMode,
    pub player_name: String,
    pub source_url: String,
    pub content_identity: u128,
    pub resume_token: u64,
}

/// Configuration for [`NetServer`].
#[derive(Clone, Debug)]
pub struct NetServerConfig {
    pub listen_addr: SocketAddr,
    pub max_players: usize,
    pub faction_mode: FactionMode,
    pub source_url: String,
    pub content_identity: u128,
    pub mod_bundles: Vec<ModBundle>,
    /// Override protocol version (defaults to [`PROTOCOL_VERSION`]; tests can set a mismatched one).
    pub protocol_version: u32,
}

impl Default for NetServerConfig {
    fn default() -> Self {
        Self {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            max_players: 8,
            faction_mode: FactionMode::SeparateColonies,
            source_url: DEFAULT_SOURCE_URL.into(),
            content_identity: 0,
            mod_bundles: Vec::new(),
            protocol_version: PROTOCOL_VERSION,
        }
    }
}

/// High-level events produced by [`NetServer::poll`].
#[derive(Clone, Debug)]
pub enum ServerEvent {
    Joined { session: SessionInfo, resumed: bool },
    Message { player: PlayerId, payload: Vec<u8> },
    Disconnected { player: PlayerId },
}

pub(super) fn check_admission(
    cfg: &NetServerConfig,
    hello: &HandshakeHello,
    active_players: usize,
    is_resume: bool,
) -> Option<HandshakeReject> {
    let srv_v = cfg.protocol_version;
    let reason = if hello.protocol_version != srv_v {
        Some(format!(
            "unsupported protocol: server v{srv_v}, client v{}",
            hello.protocol_version
        ))
    } else if !is_resume && active_players >= cfg.max_players {
        Some(format!(
            "server full ({active_players}/{})",
            cfg.max_players
        ))
    } else {
        None
    };
    reason.map(|reason| HandshakeReject {
        reason,
        server_protocol: srv_v,
        client_protocol: hello.protocol_version,
    })
}

pub(super) fn resume_token_for(pid: PlayerId) -> u64 {
    0x5EED_0000_0000_0000u64 ^ (u64::from(pid.0) * 0x9E37_79B9)
}

pub(super) fn faction_for(mode: FactionMode, pid: PlayerId) -> FactionId {
    match mode {
        FactionMode::SeparateColonies => FactionId(pid.0),
        FactionMode::CoopShared => FactionId(1),
    }
}

pub(super) fn build_welcome(
    cfg: &NetServerConfig,
    hello: &HandshakeHello,
    player_id: PlayerId,
    faction_id: FactionId,
    player_name: String,
    resume_token: u64,
) -> (HandshakeWelcome, SessionInfo) {
    let mod_bundles: Vec<ModBundle> = cfg
        .mod_bundles
        .iter()
        .filter(|b| !hello.known_mod_hashes.contains(&b.content_hash))
        .cloned()
        .collect();
    let welcome = HandshakeWelcome {
        protocol_version: cfg.protocol_version,
        player_id,
        faction_id,
        faction_mode: cfg.faction_mode,
        source_url: cfg.source_url.clone(),
        content_identity: cfg.content_identity,
        resume_token,
        mod_bundles,
    };
    let session = SessionInfo {
        player_id,
        faction_id,
        faction_mode: cfg.faction_mode,
        player_name,
        source_url: cfg.source_url.clone(),
        content_identity: cfg.content_identity,
        resume_token,
    };
    (welcome, session)
}
