//! Noumena v0.6 multiplayer transport, protocol handshake, mod bundle sync, and bandwidth stats.

pub mod handshake;
pub mod session;
pub mod transport;
pub mod wire;

pub use handshake::{
    FactionId, FactionMode, HandshakeHello, HandshakeReject, HandshakeWelcome, ModBundle, PlayerId,
    unpack_mod_bundle,
};
pub use session::{
    FactionOwnership, ViewBounds, peek_event_pos, peek_record_pos, visible_state_hash,
};
pub use transport::{ClientEvent, NetClient, NetServer, ServerEvent, SessionInfo, pack_mod_dir};
pub use wire::{BandwidthStats, MAX_FRAME_BYTES, NetFrame};

/// Network wire protocol version (v0.7 = 2). Clients refuse servers with a different version.
pub const PROTOCOL_VERSION: u32 = 2;

/// Default AGPL §13 source-code URL advertised by unmodified servers during handshake.
pub const DEFAULT_SOURCE_URL: &str = "https://git.obaven.org/jdean/Noumena";

/// Default dedicated server TCP game port.
pub const DEFAULT_GAME_PORT: u16 = 7777;
