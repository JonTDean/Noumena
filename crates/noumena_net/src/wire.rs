//! Length-prefixed postcard + adaptive zstd framing over non-blocking TCP streams.

use crate::handshake::{HandshakeHello, HandshakeReject, HandshakeWelcome};
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};

/// Hard maximum size of one framed wire message (4 MiB).
pub const MAX_FRAME_BYTES: usize = 4 << 20;
const COMPRESS_THRESHOLD: usize = 128;

/// Fast canonical XXH3-64 digest for snapshot delta deduping.
#[must_use]
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    xxhash_rust::xxh3::xxh3_64(bytes)
}

/// Exact byte & frame accounting for bandwidth budget verification.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BandwidthStats {
    pub bytes_tx: u64,
    pub bytes_rx: u64,
    pub frames_tx: u64,
    pub frames_rx: u64,
}

/// Top-level framed wire envelope exchanged between `NetClient` and `NetServer`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NetFrame {
    Hello(HandshakeHello),
    Welcome(HandshakeWelcome),
    Reject(HandshakeReject),
    App(Vec<u8>),
    Ping(u64),
    Pong(u64),
}

/// Encodes one [`NetFrame`] into `[u32 LE len][u8 compression_flag][payload]`.
pub fn encode_frame(frame: &NetFrame) -> io::Result<Vec<u8>> {
    let raw = postcard::to_stdvec(frame)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let (flag, body) = if raw.len() >= COMPRESS_THRESHOLD {
        match zstd::bulk::compress(&raw, 1) {
            Ok(comp) if comp.len() < raw.len() => (1u8, comp),
            _ => (0u8, raw),
        }
    } else {
        (0u8, raw)
    };
    let payload_len = 1 + body.len();
    if payload_len > MAX_FRAME_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "encoded frame exceeds MAX_FRAME_BYTES",
        ));
    }
    let mut out = Vec::with_capacity(4 + payload_len);
    out.extend_from_slice(&(payload_len as u32).to_le_bytes());
    out.push(flag);
    out.extend_from_slice(&body);
    Ok(out)
}

/// Decodes one frame body (`[u8 flag][payload]`) into a [`NetFrame`].
pub fn decode_body(body: &[u8]) -> io::Result<NetFrame> {
    let (&flag, rest) = body
        .split_first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "empty frame"))?;
    let raw = match flag {
        0 => rest.to_vec(),
        1 => zstd::bulk::decompress(rest, MAX_FRAME_BYTES)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unknown compression flag",
            ));
        }
    };
    postcard::from_bytes(&raw)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

/// Incremental non-blocking frame reader and writer buffer for one TCP connection.
#[derive(Debug, Default)]
pub struct FrameBuffer {
    read_buf: Vec<u8>,
    write_buf: Vec<u8>,
    write_pos: usize,
    pub stats: BandwidthStats,
}

impl FrameBuffer {
    pub fn queue(&mut self, frame: &NetFrame) -> io::Result<()> {
        let encoded = encode_frame(frame)?;
        self.write_buf.extend_from_slice(&encoded);
        self.stats.frames_tx = self.stats.frames_tx.saturating_add(1);
        Ok(())
    }

    pub fn flush(&mut self, stream: &mut impl Write) -> io::Result<()> {
        while self.write_pos < self.write_buf.len() {
            match stream.write(&self.write_buf[self.write_pos..]) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "peer closed write half",
                    ));
                }
                Ok(n) => {
                    self.write_pos += n;
                    self.stats.bytes_tx = self.stats.bytes_tx.saturating_add(n as u64);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        if self.write_pos == self.write_buf.len() {
            self.write_buf.clear();
            self.write_pos = 0;
        } else if self.write_pos > 65_536 {
            self.write_buf.drain(..self.write_pos);
            self.write_pos = 0;
        }
        Ok(())
    }

    /// Reads available bytes without blocking and returns all complete frames decoded.
    pub fn poll_read(&mut self, stream: &mut impl Read) -> io::Result<(Vec<NetFrame>, bool)> {
        let mut chunk = [0u8; 16_384];
        let mut closed = false;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => {
                    closed = true;
                    break;
                }
                Ok(n) => {
                    self.read_buf.extend_from_slice(&chunk[..n]);
                    self.stats.bytes_rx = self.stats.bytes_rx.saturating_add(n as u64);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        let mut frames = Vec::new();
        while self.read_buf.len() >= 4 {
            let len = u32::from_le_bytes(self.read_buf[0..4].try_into().unwrap()) as usize;
            if len == 0 || len > MAX_FRAME_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "frame length out of bounds",
                ));
            }
            if self.read_buf.len() < 4 + len {
                break;
            }
            let frame = decode_body(&self.read_buf[4..4 + len])?;
            self.read_buf.drain(..4 + len);
            self.stats.frames_rx = self.stats.frames_rx.saturating_add(1);
            frames.push(frame);
        }
        Ok((frames, closed))
    }

    #[must_use]
    pub fn has_pending_writes(&self) -> bool {
        self.write_pos < self.write_buf.len()
    }
}
