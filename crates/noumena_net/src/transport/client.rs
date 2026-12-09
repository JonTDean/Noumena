//! Non-blocking TCP client with protocol-version guard, AGPL §13 metadata, and mod sync.

use super::SessionInfo;
use crate::{
    PROTOCOL_VERSION,
    handshake::{HandshakeHello, ModBundle},
    wire::{BandwidthStats, FrameBuffer, NetFrame},
};
use std::{
    io,
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

/// Events returned by [`NetClient::poll`].
#[derive(Clone, Debug)]
pub enum ClientEvent {
    Message(Vec<u8>),
    Disconnected(String),
}

/// Connected multiplayer client speaking [`PROTOCOL_VERSION`].
#[derive(Debug)]
pub struct NetClient {
    stream: TcpStream,
    buf: FrameBuffer,
    session: SessionInfo,
    received_mods: Vec<ModBundle>,
}

impl NetClient {
    /// Connects to `addr`, performs the protocol handshake, and validates `PROTOCOL_VERSION`.
    pub fn connect(
        addr: SocketAddr,
        player_name: impl Into<String>,
        resume_token: Option<u64>,
        known_mod_hashes: Vec<u64>,
        timeout: Duration,
    ) -> Result<Self, String> {
        Self::connect_with_protocol(
            addr,
            PROTOCOL_VERSION,
            player_name.into(),
            resume_token,
            known_mod_hashes,
            timeout,
        )
    }

    /// Connects using an explicit protocol version (useful for negative protocol-mismatch tests).
    pub fn connect_with_protocol(
        addr: SocketAddr,
        protocol_version: u32,
        player_name: String,
        resume_token: Option<u64>,
        known_mod_hashes: Vec<u64>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let mut stream = TcpStream::connect_timeout(&addr, timeout)
            .map_err(|e| format!("connect {addr}: {e}"))?;
        let _ = stream.set_nodelay(true);
        stream
            .set_nonblocking(true)
            .map_err(|e| format!("set nonblocking: {e}"))?;
        let mut buf = FrameBuffer::default();
        buf.queue(&NetFrame::Hello(HandshakeHello {
            protocol_version,
            player_name: player_name.clone(),
            resume_token,
            known_mod_hashes,
        }))
        .map_err(|e| format!("queue hello: {e}"))?;

        let deadline = Instant::now() + timeout;
        loop {
            buf.flush(&mut stream)
                .map_err(|e| format!("flush handshake: {e}"))?;
            let (frames, closed) = buf
                .poll_read(&mut stream)
                .map_err(|e| format!("read handshake: {e}"))?;
            for frame in frames {
                match frame {
                    NetFrame::Welcome(w) => {
                        if w.protocol_version != PROTOCOL_VERSION {
                            return Err(format!(
                                "incompatible server protocol v{} (client supports v{})",
                                w.protocol_version, PROTOCOL_VERSION
                            ));
                        }
                        let session = SessionInfo {
                            player_id: w.player_id,
                            faction_id: w.faction_id,
                            faction_mode: w.faction_mode,
                            player_name,
                            source_url: w.source_url,
                            content_identity: w.content_identity,
                            resume_token: w.resume_token,
                        };
                        return Ok(Self {
                            stream,
                            buf,
                            session,
                            received_mods: w.mod_bundles,
                        });
                    }
                    NetFrame::Reject(r) => {
                        return Err(format!(
                            "server rejected connection (server v{}, client v{}): {}",
                            r.server_protocol, r.client_protocol, r.reason
                        ));
                    }
                    _ => {}
                }
            }
            if closed {
                return Err("server closed connection during handshake".into());
            }
            if Instant::now() >= deadline {
                return Err("handshake timed out".into());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[must_use]
    pub fn session(&self) -> &SessionInfo {
        &self.session
    }

    #[must_use]
    pub fn received_mods(&self) -> &[ModBundle] {
        &self.received_mods
    }

    #[must_use]
    pub fn stats(&self) -> BandwidthStats {
        self.buf.stats
    }

    pub fn send(&mut self, payload: Vec<u8>) -> io::Result<()> {
        self.buf.queue(&NetFrame::App(payload))?;
        self.buf.flush(&mut self.stream)
    }

    pub fn poll(&mut self) -> Vec<ClientEvent> {
        let mut out = Vec::new();
        if let Err(e) = self.buf.flush(&mut self.stream) {
            out.push(ClientEvent::Disconnected(e.to_string()));
            return out;
        }
        match self.buf.poll_read(&mut self.stream) {
            Ok((frames, closed)) => {
                for frame in frames {
                    if let NetFrame::App(payload) = frame {
                        out.push(ClientEvent::Message(payload));
                    }
                }
                if closed {
                    out.push(ClientEvent::Disconnected("server disconnected".into()));
                }
            }
            Err(e) => out.push(ClientEvent::Disconnected(e.to_string())),
        }
        out
    }
}
