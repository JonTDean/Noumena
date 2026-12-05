use crate::{Bounds, Coord};
use crate::{HostError, HostResult};

/// The legal directed movements from one tile inside an admitted navigation domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NeighborRequest {
    pub bounds: Bounds,
    pub start: Coord,
}

/// Bit (6 * horizontal + vertical) encodes one direct edge from the source.
/// Horizontal offsets are +X, +Y, -X, -Y and unchanged XY. Vertical offsets
/// are 0, +1, -1, -2, -3 and -4. The unchanged tile and bits 30..32 are reserved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EdgeMask(u32);

impl EdgeMask {
    pub fn from_bits(bits: u32) -> HostResult<Self> {
        if bits & ((3 << 30) | (1 << 24)) != 0 {
            return Err(HostError::malformed("reserved navigation edge bit"));
        }
        Ok(Self(bits))
    }
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Records a supported offset, returning false for an unrepresentable or stationary step.
    pub fn insert(&mut self, from: Coord, to: Coord) -> bool {
        if let Some(bit) = bit(from, to) {
            self.0 |= bit;
            true
        } else {
            false
        }
    }
    pub fn contains(self, from: Coord, to: Coord) -> bool {
        bit(from, to).is_some_and(|bit| self.0 & bit != 0)
    }
}

fn bit(from: Coord, to: Coord) -> Option<u32> {
    let delta = |a: i32, b: i32| i64::from(b) - i64::from(a);
    let h = match (delta(from.x, to.x), delta(from.y, to.y)) {
        (1, 0) => 0,
        (0, 1) => 1,
        (-1, 0) => 2,
        (0, -1) => 3,
        (0, 0) => 4,
        _ => return None,
    };
    let dz = delta(from.z, to.z);
    let v = match dz {
        0 if h != 4 => 0,
        1 => 1,
        -4..=-1 => 1 - dz,
        _ => return None,
    };
    Some(1 << (h * 6 + v))
}
