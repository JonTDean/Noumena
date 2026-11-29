//! A clipped view and a lazy, nearest-first traversal of its unsent slices.

mod bounds;

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use bevy_math::IVec3;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, WorldConfig};

use self::bounds::Bounds;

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

impl From<Slice> for [i32; 3] {
    fn from(slice: Slice) -> Self {
        [slice.level, slice.y, slice.x]
    }
}

impl From<[i32; 3]> for Slice {
    fn from([level, y, x]: [i32; 3]) -> Self {
        Self { level, y, x }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Region {
    bounds: Bounds,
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
                bounds: Bounds::new(Slice::from_tile(low), Slice::from_tile(high)),
                centre: Slice::from_tile(centre),
                tile_centre_twice: std::array::from_fn(|axis| {
                    i64::from(low[axis]) + i64::from(high[axis])
                }),
            },
            centre,
        ))
    }

    pub fn contains(self, slice: Slice) -> bool {
        self.bounds
            .intersection(Bounds::new(slice, slice))
            .is_some()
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

/// A disjoint partition of the unsent slices. Each box is queued by its nearest slice.
#[derive(Default)]
pub(super) struct Frontier {
    region: Option<Region>,
    queue: BinaryHeap<Reverse<(i128, Slice, Bounds)>>,
}

impl Frontier {
    /// Reprioritizes outstanding boxes. Returns whether the subscribed slice bounds changed.
    pub fn set_region(&mut self, region: Option<Region>) -> bool {
        let previous = std::mem::replace(&mut self.region, region);
        let changed = previous.map(|region| region.bounds) != region.map(|region| region.bounds);
        if previous == region {
            return false;
        }
        if let Some(region) = region {
            let prior_bounds = previous.map(|prior| prior.bounds);
            let retained = std::mem::take(&mut self.queue)
                .into_iter()
                .filter_map(|Reverse((_, _, pending))| pending.intersection(region.bounds));
            let priorities = retained
                .chain(region.bounds.without(prior_bounds))
                .map(|pending| priority(region, pending))
                .collect::<Vec<_>>();
            self.queue = BinaryHeap::from(priorities);
        } else {
            self.queue.clear();
        }
        changed
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn next(&mut self) -> Option<Slice> {
        let region = self.region?;
        let Reverse((_, slice, pending)) = self.queue.pop()?;
        let sent = Bounds::new(slice, slice);
        self.queue.extend(
            pending
                .without(Some(sent))
                .map(|part| priority(region, part)),
        );
        Some(slice)
    }
}

fn priority(region: Region, pending: Bounds) -> Reverse<(i128, Slice, Bounds)> {
    let slice = pending.nearest(region.centre);
    Reverse((region.distance_squared(slice), slice, pending))
}
