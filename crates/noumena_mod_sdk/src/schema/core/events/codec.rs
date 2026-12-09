//! Compact binary wire codecs for `ActiveEventRecord`, `DirectorState`, and `EventCommand`.

use super::{ActiveEventRecord, DirectorState, EventCause, EventCommand, EventKind};
use crate::{Coord, FaultCode, HostError, HostResult};

const EVENT_MAGIC: &[u8; 4] = b"EV01";
const DIRECTOR_MAGIC: &[u8; 4] = b"DR01";
const CMD_MAGIC: &[u8; 4] = b"EC01";

fn bad(msg: &str) -> HostError {
    HostError::new(FaultCode::Malformed, msg)
}

fn take<const N: usize>(buf: &mut &[u8]) -> HostResult<[u8; N]> {
    let (head, tail) = buf.split_at_checked(N).ok_or_else(|| bad("event eof"))?;
    *buf = tail;
    Ok(head.try_into().expect("fixed size"))
}

fn put_coord(out: &mut Vec<u8>, c: Coord) {
    out.extend_from_slice(&c.x.to_le_bytes());
    out.extend_from_slice(&c.y.to_le_bytes());
    out.extend_from_slice(&c.z.to_le_bytes());
}

fn read_coord(buf: &mut &[u8]) -> HostResult<Coord> {
    Ok(Coord {
        x: i32::from_le_bytes(take(buf)?),
        y: i32::from_le_bytes(take(buf)?),
        z: i32::from_le_bytes(take(buf)?),
    })
}

impl ActiveEventRecord {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(36);
        let (tag, custom_id) = self.kind.to_tag();
        out.extend_from_slice(EVENT_MAGIC);
        out.push(tag);
        out.extend_from_slice(&custom_id.to_le_bytes());
        out.push(self.cause as u8);
        put_coord(&mut out, self.center);
        out.extend_from_slice(&self.radius.to_le_bytes());
        out.push(self.intensity);
        out.extend_from_slice(&self.remaining_ticks.to_le_bytes());
        out.extend_from_slice(&self.custom_tag.to_le_bytes());
        out.extend_from_slice(&self.started_tick.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut b = bytes
            .strip_prefix(EVENT_MAGIC)
            .ok_or_else(|| bad("bad EV01 magic"))?;
        let tag = take::<1>(&mut b)?[0];
        let custom_id = u16::from_le_bytes(take(&mut b)?);
        let kind = EventKind::from_tag(tag, custom_id).ok_or_else(|| bad("event kind"))?;
        let cause = EventCause::from_u8(take::<1>(&mut b)?[0]).ok_or_else(|| bad("event cause"))?;
        let center = read_coord(&mut b)?;
        let radius = u16::from_le_bytes(take(&mut b)?);
        let intensity = take::<1>(&mut b)?[0];
        let remaining_ticks = u32::from_le_bytes(take(&mut b)?);
        let custom_tag = u16::from_le_bytes(take(&mut b)?);
        let started_tick = u64::from_le_bytes(take(&mut b)?);
        if !b.is_empty() {
            return Err(bad("trailing EV01 bytes"));
        }
        Ok(Self {
            kind,
            cause,
            center,
            radius,
            intensity,
            remaining_ticks,
            custom_tag,
            started_tick,
        })
    }
}

impl DirectorState {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(32);
        out.extend_from_slice(DIRECTOR_MAGIC);
        out.extend_from_slice(&self.tension.to_le_bytes());
        out.extend_from_slice(&self.eco_pressure.to_le_bytes());
        out.extend_from_slice(&self.colony_pressure.to_le_bytes());
        out.extend_from_slice(&self.relief_ticks.to_le_bytes());
        out.extend_from_slice(&self.total_triggered.to_le_bytes());
        out.extend_from_slice(&self.chain_count.to_le_bytes());
        out.extend_from_slice(&self.ui_actions_handled.to_le_bytes());
        out.extend_from_slice(&self.last_eval_tick.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut b = bytes
            .strip_prefix(DIRECTOR_MAGIC)
            .ok_or_else(|| bad("bad DR01 magic"))?;
        let state = Self {
            tension: u16::from_le_bytes(take(&mut b)?),
            eco_pressure: u16::from_le_bytes(take(&mut b)?),
            colony_pressure: u16::from_le_bytes(take(&mut b)?),
            relief_ticks: u16::from_le_bytes(take(&mut b)?),
            total_triggered: u32::from_le_bytes(take(&mut b)?),
            chain_count: u32::from_le_bytes(take(&mut b)?),
            ui_actions_handled: u32::from_le_bytes(take(&mut b)?),
            last_eval_tick: u64::from_le_bytes(take(&mut b)?),
        };
        if !b.is_empty() {
            return Err(bad("trailing DR01 bytes"));
        }
        Ok(state)
    }
}

impl EventCommand {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(48);
        out.extend_from_slice(CMD_MAGIC);
        match self {
            Self::TriggerEvent {
                kind,
                cause,
                center,
                radius,
                intensity,
                duration,
                custom_tag,
            } => {
                let (tag, cid) = kind.to_tag();
                out.extend_from_slice(&[0, tag]);
                out.extend_from_slice(&cid.to_le_bytes());
                out.push(*cause as u8);
                put_coord(&mut out, *center);
                out.extend_from_slice(&radius.to_le_bytes());
                out.push(*intensity);
                out.extend_from_slice(&duration.to_le_bytes());
                out.extend_from_slice(&custom_tag.to_le_bytes());
            }
            Self::CancelEvent { entity } => {
                out.push(1);
                out.extend_from_slice(&entity.to_le_bytes());
            }
            Self::UiAction {
                extension_id,
                action_code,
                target,
            } => {
                out.push(2);
                let bytes = extension_id.as_bytes();
                out.extend_from_slice(&(bytes.len().min(96) as u16).to_le_bytes());
                out.extend_from_slice(&bytes[..bytes.len().min(96)]);
                out.extend_from_slice(&action_code.to_le_bytes());
                put_coord(&mut out, *target);
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut b = bytes
            .strip_prefix(CMD_MAGIC)
            .ok_or_else(|| bad("bad EC01 magic"))?;
        let cmd = match take::<1>(&mut b)?[0] {
            0 => {
                let tag = take::<1>(&mut b)?[0];
                let cid = u16::from_le_bytes(take(&mut b)?);
                let kind = EventKind::from_tag(tag, cid).ok_or_else(|| bad("cmd event kind"))?;
                let cause = EventCause::from_u8(take::<1>(&mut b)?[0])
                    .ok_or_else(|| bad("cmd event cause"))?;
                Self::TriggerEvent {
                    kind,
                    cause,
                    center: read_coord(&mut b)?,
                    radius: u16::from_le_bytes(take(&mut b)?),
                    intensity: take::<1>(&mut b)?[0],
                    duration: u32::from_le_bytes(take(&mut b)?),
                    custom_tag: u16::from_le_bytes(take(&mut b)?),
                }
            }
            1 => Self::CancelEvent {
                entity: u64::from_le_bytes(take(&mut b)?),
            },
            2 => {
                let len = usize::from(u16::from_le_bytes(take(&mut b)?));
                if len > 96 || b.len() < len {
                    return Err(bad("ui ext id len"));
                }
                let (id_bytes, rest) = b.split_at(len);
                b = rest;
                let extension_id = core::str::from_utf8(id_bytes)
                    .map_err(|_| bad("ui ext utf8"))?
                    .to_owned();
                Self::UiAction {
                    extension_id,
                    action_code: u16::from_le_bytes(take(&mut b)?),
                    target: read_coord(&mut b)?,
                }
            }
            _ => return Err(bad("unknown EC01 tag")),
        };
        if !b.is_empty() {
            return Err(bad("trailing EC01 bytes"));
        }
        Ok(cmd)
    }
}
