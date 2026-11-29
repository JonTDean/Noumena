//! Inclusive bounds in (level, y, x) slice coordinates.

use noumena_world::CHUNK_SIZE_XY;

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

    pub fn contains(self, at: Slice) -> bool {
        let at: [i32; 3] = at.into();
        (0..3).all(|axis| (self.low[axis]..=self.high[axis]).contains(&at[axis]))
    }

    /// Divides a nontrivial box around its longest axis midpoint.
    pub fn bisect(self) -> Option<[Self; 2]> {
        let axis = (0..3).max_by_key(|&axis| self.high[axis] - self.low[axis])?;
        let width = self.high[axis] - self.low[axis];
        if width == 0 {
            return None;
        }
        let middle = self.low[axis] + width / 2;
        let mut left = self;
        left.high[axis] = middle;
        let mut right = self;
        right.low[axis] = middle + 1;
        Some([left, right])
    }

    /// The exact discrete distance bound, without materializing a slice candidate.
    pub fn min_distance_squared(self, centre_twice: [i64; 3]) -> i128 {
        let units = [1, i64::from(CHUNK_SIZE_XY), i64::from(CHUNK_SIZE_XY)];
        (0..3)
            .map(|axis| {
                let spacing = 2 * units[axis];
                let offset = units[axis] - 1;
                let low = i64::from(self.low[axis]) * spacing + offset;
                let high = i64::from(self.high[axis]) * spacing + offset;
                let centre = centre_twice[axis];
                let gap = if centre < low {
                    low - centre
                } else if centre > high {
                    centre - high
                } else {
                    let remainder = (centre - low) % spacing;
                    remainder.min(spacing - remainder)
                };
                i128::from(gap).pow(2)
            })
            .sum()
    }
}
