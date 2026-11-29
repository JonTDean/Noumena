//! Inclusive bounds in (level, y, x) slice coordinates.

use super::Slice;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Bounds {
    low: [i32; 3],
    high: [i32; 3],
}

impl Bounds {
    pub fn new(low: Slice, high: Slice) -> Self {
        Self {
            low: low.into(),
            high: high.into(),
        }
    }

    pub fn nearest(self, centre: Slice) -> Slice {
        let at: [i32; 3] = centre.into();
        std::array::from_fn(|axis| at[axis].clamp(self.low[axis], self.high[axis])).into()
    }

    pub fn intersection(self, other: Self) -> Option<Self> {
        let low = std::array::from_fn(|axis| self.low[axis].max(other.low[axis]));
        let high = std::array::from_fn(|axis| self.high[axis].min(other.high[axis]));
        (0..3)
            .all(|axis| low[axis] <= high[axis])
            .then_some(Self { low, high })
    }

    /// Disjoint boxes covering the part of this box outside `other`.
    pub fn without(self, other: Option<Self>) -> impl Iterator<Item = Self> {
        let mut parts = [None; 6];
        if let Some(overlap) = other.and_then(|other| self.intersection(other)) {
            let mut core = self;
            for axis in 0..3 {
                if core.low[axis] < overlap.low[axis] {
                    let mut slab = core;
                    slab.high[axis] = overlap.low[axis] - 1;
                    parts[2 * axis] = Some(slab);
                    core.low[axis] = overlap.low[axis];
                }
                if core.high[axis] > overlap.high[axis] {
                    let mut slab = core;
                    slab.low[axis] = overlap.high[axis] + 1;
                    parts[2 * axis + 1] = Some(slab);
                    core.high[axis] = overlap.high[axis];
                }
            }
        } else {
            parts[0] = Some(self);
        }
        parts.into_iter().flatten()
    }
}
