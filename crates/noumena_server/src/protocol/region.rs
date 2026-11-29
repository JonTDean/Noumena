//! A clipped view and a lazy, nearest-first traversal of its slices.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use bevy_math::IVec3;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, WorldConfig};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Slice {
    pub level: i32,
    pub y: i32,
    pub x: i32,
}

impl Slice {
    pub fn coord(self) -> ChunkCoord {
        ChunkCoord(IVec3::new(self.x, self.y, self.level / CHUNK_SIZE_Z))
    }

    fn from_tile(at: IVec3) -> Self {
        Self {
            level: at.z,
            y: at.y / CHUNK_SIZE_XY,
            x: at.x / CHUNK_SIZE_XY,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Region {
    low: Slice,
    high: Slice,
    centre: Slice,
    tile_centre_twice: [i64; 3],
}

impl Region {
    pub fn clip(min: IVec3, max: IVec3, config: &WorldConfig) -> Option<(Self, IVec3)> {
        let extent = IVec3::new(
            config.width as i32,
            config.depth as i32,
            config.levels as i32,
        );
        let low = min.max(IVec3::ZERO);
        let high = max.min(extent);
        if !low.cmplt(high).all() {
            return None;
        }
        let high = high - IVec3::ONE;
        let centre = low + (high - low) / 2;
        Some((
            Self {
                low: Slice::from_tile(low),
                high: Slice::from_tile(high),
                centre: Slice::from_tile(centre),
                tile_centre_twice: std::array::from_fn(|axis| {
                    i64::from(low[axis]) + i64::from(high[axis])
                }),
            },
            centre,
        ))
    }

    pub fn contains(self, slice: Slice) -> bool {
        (self.low.x..=self.high.x).contains(&slice.x)
            && (self.low.y..=self.high.y).contains(&slice.y)
            && (self.low.level..=self.high.level).contains(&slice.level)
    }

    fn distance_squared(self, slice: Slice) -> i128 {
        let xy_centre = |at| i64::from(CHUNK_SIZE_XY) * (2 * i64::from(at) + 1) - 1;
        let at = [
            xy_centre(slice.x),
            xy_centre(slice.y),
            i64::from(slice.level) * 2,
        ];
        at.into_iter()
            .zip(self.tile_centre_twice)
            .map(|(a, b)| i128::from(a - b).pow(2))
            .sum()
    }
}

#[derive(Default)]
pub(super) struct Frontier {
    region: Option<Region>,
    queue: BinaryHeap<Reverse<(i128, Slice)>>,
}

impl Frontier {
    pub fn set_region(&mut self, region: Option<Region>) -> bool {
        if self.region == region {
            return false;
        }
        self.region = region;
        self.queue.clear();
        if let Some(region) = region {
            self.queue.push(Reverse((
                region.distance_squared(region.centre),
                region.centre,
            )));
        }
        true
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn next(&mut self) -> Option<Slice> {
        let region = self.region?;
        let Reverse((_, slice)) = self.queue.pop()?;
        let centre = region.centre;
        // Each slice has a unique parent: step towards the centre in x first, then y, then z.
        // Following that tree keeps the frontier proportional to the work already done.
        let mut push = |child| {
            if region.contains(child) {
                self.queue
                    .push(Reverse((region.distance_squared(child), child)));
            }
        };
        for direction in [-1, 1] {
            if (slice.x - centre.x) * direction >= 0 {
                push(Slice {
                    x: slice.x + direction,
                    ..slice
                });
            }
            if slice.x == centre.x {
                if (slice.y - centre.y) * direction >= 0 {
                    push(Slice {
                        y: slice.y + direction,
                        ..slice
                    });
                }
                if slice.y == centre.y && (slice.level - centre.level) * direction >= 0 {
                    push(Slice {
                        level: slice.level + direction,
                        ..slice
                    });
                }
            }
        }
        Some(slice)
    }
}
