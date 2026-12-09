//! Multi-client non-blocking TCP server with handshake, reconnect tokens, and mod distribution.

use super::{
    NetServerConfig, ServerEvent, SessionInfo, build_welcome, check_admission, faction_for,
    resume_token_for,
};
use crate::{
    handshake::{FactionId, HandshakeHello, PlayerId},
    wire::{BandwidthStats, FrameBuffer, NetFrame},
};
use std::{
    collections::BTreeMap,
    io,
    net::{SocketAddr, TcpListener, TcpStream},
};

struct Peer {
    stream: TcpStream,
    buf: FrameBuffer,
    session: Option<SessionInfo>,
}

/// Non-blocking TCP server hosting up to `max_players` concurrent clients.
pub struct NetServer {
    listener: TcpListener,
    local_addr: SocketAddr,
    config: NetServerConfig,
    next_conn: u64,
    next_player: u32,
    peers: BTreeMap<u64, Peer>,
    by_player: BTreeMap<PlayerId, u64>,
    resume_table: BTreeMap<u64, (PlayerId, FactionId, String)>,
}

impl NetServer {
    pub fn bind(config: NetServerConfig) -> io::Result<Self> {
        let listener = TcpListener::bind(config.listen_addr)?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            local_addr: listener.local_addr()?,
            listener,
            config,
            next_conn: 1,
            next_player: 1,
            peers: BTreeMap::new(),
            by_player: BTreeMap::new(),
            resume_table: BTreeMap::new(),
        })
    }

    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    #[must_use]
    pub fn player_stats(&self, player: PlayerId) -> Option<BandwidthStats> {
        self.by_player
            .get(&player)
            .and_then(|cid| self.peers.get(cid))
            .map(|p| p.buf.stats)
    }

    pub fn send_to(&mut self, player: PlayerId, payload: Vec<u8>) -> io::Result<()> {
        let Some(&cid) = self.by_player.get(&player) else {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "unknown player",
            ));
        };
        let Some(peer) = self.peers.get_mut(&cid) else {
            return Err(io::Error::new(io::ErrorKind::NotConnected, "missing peer"));
        };
        peer.buf.queue(&NetFrame::App(payload))?;
        let _ = peer.buf.flush(&mut peer.stream);
        Ok(())
    }

    pub fn poll(&mut self) -> Vec<ServerEvent> {
        let mut events = Vec::new();
        while let Ok((stream, _)) = self.listener.accept() {
            let _ = stream.set_nonblocking(true);
            let _ = stream.set_nodelay(true);
            let cid = self.next_conn;
            self.next_conn += 1;
            self.peers.insert(
                cid,
                Peer {
                    stream,
                    buf: FrameBuffer::default(),
                    session: None,
                },
            );
        }

        let cids: Vec<u64> = self.peers.keys().copied().collect();
        let mut drop_cids = Vec::new();
        for cid in cids {
            let poll_res = {
                let Some(peer) = self.peers.get_mut(&cid) else {
                    continue;
                };
                peer.buf
                    .flush(&mut peer.stream)
                    .and_then(|()| peer.buf.poll_read(&mut peer.stream))
            };
            let Ok((frames, closed)) = poll_res else {
                drop_cids.push(cid);
                continue;
            };
            for frame in frames {
                match frame {
                    NetFrame::Hello(hello) => {
                        if let Some(ev) = self.admit_hello(cid, hello) {
                            events.push(ev);
                        } else {
                            drop_cids.push(cid);
                            break;
                        }
                    }
                    NetFrame::App(payload) => {
                        if let Some(pid) = self
                            .peers
                            .get(&cid)
                            .and_then(|p| p.session.as_ref())
                            .map(|s| s.player_id)
                        {
                            events.push(ServerEvent::Message {
                                player: pid,
                                payload,
                            });
                        }
                    }
                    NetFrame::Ping(seq) => {
                        if let Some(peer) = self.peers.get_mut(&cid) {
                            let _ = peer.buf.queue(&NetFrame::Pong(seq));
                            let _ = peer.buf.flush(&mut peer.stream);
                        }
                    }
                    _ => {}
                }
            }
            if closed {
                drop_cids.push(cid);
            }
        }

        for cid in drop_cids {
            if let Some(peer) = self.peers.remove(&cid)
                && let Some(s) = peer.session
                && self.by_player.get(&s.player_id) == Some(&cid)
            {
                self.by_player.remove(&s.player_id);
                events.push(ServerEvent::Disconnected {
                    player: s.player_id,
                });
            }
        }
        events
    }

    fn admit_hello(&mut self, cid: u64, hello: HandshakeHello) -> Option<ServerEvent> {
        let resumed_entry = hello
            .resume_token
            .and_then(|t| self.resume_table.get(&t).cloned());
        if let Some(reject) = check_admission(
            &self.config,
            &hello,
            self.by_player.len(),
            resumed_entry.is_some(),
        ) {
            if let Some(p) = self.peers.get_mut(&cid) {
                let _ = p.buf.queue(&NetFrame::Reject(reject));
                let _ = p.buf.flush(&mut p.stream);
            }
            return None;
        }
        let (player_id, faction_id, player_name, resume_token, resumed) =
            if let Some((pid, fid, name)) = resumed_entry {
                (pid, fid, name, hello.resume_token.unwrap_or(0), true)
            } else {
                let pid = PlayerId(self.next_player);
                self.next_player += 1;
                let fid = faction_for(self.config.faction_mode, pid);
                let tok = resume_token_for(pid);
                self.resume_table
                    .insert(tok, (pid, fid, hello.player_name.clone()));
                (pid, fid, hello.player_name.clone(), tok, false)
            };
        let (welcome, session) = build_welcome(
            &self.config,
            &hello,
            player_id,
            faction_id,
            player_name,
            resume_token,
        );
        if let Some(p) = self.peers.get_mut(&cid) {
            p.session = Some(session.clone());
            let _ = p.buf.queue(&NetFrame::Welcome(welcome));
            let _ = p.buf.flush(&mut p.stream);
        }
        self.by_player.insert(player_id, cid);
        Some(ServerEvent::Joined { session, resumed })
    }
}
