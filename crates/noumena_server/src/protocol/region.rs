//! A clipped view and a lazy, nearest-first traversal of its unsent slices.

mod bounds;
mod coverage;
#[cfg(test)]
#[path = "../../tests/scenarios/frontier_work.rs"]
mod tests;

use bevy_math::IVec3;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, WorldConfig};

use self::bounds::Bounds;
use self::coverage::Coverage;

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
    extent: Bounds,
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
                extent: Bounds::new(
                    Slice::from_tile(IVec3::ZERO),
                    Slice::from_tile(extent - IVec3::ONE),
                ),
                centre: Slice::from_tile(centre),
                tile_centre_twice: std::array::from_fn(|axis| {
                    i64::from(low[2 - axis]) + i64::from(high[2 - axis])
                }),
            },
            centre,
        ))
    }

    pub fn contains(self, slice: Slice) -> bool {
        self.bounds.contains(slice)
    }
}

#[derive(Default)]
pub(super) struct Frontier {
    region: Option<Region>,
    delivered: Coverage,
    exhausted: bool,
}

impl Frontier {
    /// Returns whether the subscribed slice bounds changed.
    pub fn set_region(&mut self, region: Option<Region>) -> bool {
        let previous = std::mem::replace(&mut self.region, region);
        if previous.map(|r| (r.bounds, r.extent)) == region.map(|r| (r.bounds, r.extent)) {
            return false;
        }
        if let Some(region) = region
            && previous.is_some_and(|previous| previous.extent == region.extent)
        {
            self.delivered.retain_inside(region.extent, region.bounds);
        } else {
            self.delivered = Coverage::Empty;
        }
        self.exhausted = false;
        true
    }

    pub fn is_empty(&self) -> bool {
        self.exhausted || self.region.is_none()
    }

    pub fn next(&mut self) -> Option<Slice> {
        let region = self.region.filter(|_| !self.exhausted)?;
        let Some(pending) = self.delivered.nearest_pending_box(region) else {
            self.exhausted = true;
            return None;
        };
        #[cfg(test)]
        tests::record_candidate();
        let slice = pending.nearest(region.centre);
        self.delivered.mark(region.extent, slice);
        Some(slice)
    }
}
