use super::w;
use crate::{Batch, Bounds, Coord, EntityId, FaultCode, HostError, HostResult};

impl From<Coord> for w::Coord {
    fn from(p: Coord) -> Self {
        Self {
            x: p.x,
            y: p.y,
            z: p.z,
        }
    }
}
impl From<w::Coord> for Coord {
    fn from(p: w::Coord) -> Self {
        Self {
            x: p.x,
            y: p.y,
            z: p.z,
        }
    }
}
impl From<Bounds> for w::Bounds {
    fn from(b: Bounds) -> Self {
        Self {
            min: b.min.into(),
            max: b.max.into(),
        }
    }
}
impl From<w::Bounds> for Bounds {
    fn from(b: w::Bounds) -> Self {
        Self {
            min: b.min.into(),
            max: b.max.into(),
        }
    }
}
impl From<w::HostError> for HostError {
    fn from(e: w::HostError) -> Self {
        use w::FaultCode as W;
        let code = match e.code {
            W::Malformed => FaultCode::Malformed,
            W::InvalidId => FaultCode::InvalidId,
            W::Limit => FaultCode::Limit,
            W::Unavailable => FaultCode::Unavailable,
            W::ReadOnly => FaultCode::ReadOnly,
            W::InvalidTransition => FaultCode::InvalidTransition,
            W::Footprint => FaultCode::Footprint,
            W::Protocol => FaultCode::Protocol,
            W::Trap => FaultCode::Trap,
            W::Fuel => FaultCode::Fuel,
            W::Memory => FaultCode::Memory,
            W::Watchdog => FaultCode::Watchdog,
            W::Incompatible => FaultCode::Incompatible,
        };
        Self::new(code, e.message)
    }
}
pub(super) fn batch(b: w::Batch) -> HostResult<Batch> {
    Ok(Batch {
        bytes: b.bytes,
        next: b.next.map(EntityId::new).transpose()?,
    })
}
