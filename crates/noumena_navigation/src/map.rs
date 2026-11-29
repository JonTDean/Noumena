mod bounds;
mod edges;
use crate::regions::Regions;
pub(crate) use edges::CARDINAL;

use bevy_math::IVec3;
use noumena_world::{ChunkCoord, ChunkStore, Shape, WorldGen};

pub use bounds::{MapError, NavigationBounds};

/// A snapshot for a single bounded habitat. Call refresh at the terrain decision boundary.
#[derive(Debug)]
pub struct NavigationMap {
    pub(crate) bounds: NavigationBounds,
    pub(crate) tiles: Vec<Shape>,
    revisions: Vec<(IVec3, u64)>,
    pub(crate) regions: Regions,
    pub(crate) routes: crate::path::RouteCache,
}

impl NavigationMap {
    pub fn build(
        generator: &WorldGen,
        store: &mut ChunkStore,
        bounds: NavigationBounds,
    ) -> Result<Self, MapError> {
        if !generator.in_world(bounds.max) {
            return Err(MapError::OutsideWorld);
        }
        store.prepare_chunks(bounds.required_chunks())?;
        let mut tiles = vec![Shape::Solid; bounds.volume()];
        let mut revisions = Vec::new();
        for coord in bounds.required_chunks() {
            let (min, max) = bounds.chunk_tiles(coord);
            for z in min.z..=max.z {
                let pos = IVec3::new(min.x, min.y, z);
                revisions.push((pos, store.walkability_revision(pos)));
            }
            let chunk = store.try_chunk(generator, coord)?;
            for z in min.z..=max.z {
                for y in min.y..=max.y {
                    let row = IVec3::new(min.x, y, z);
                    let index = bounds.index(row);
                    let local = ChunkCoord::local_index(row);
                    for dx in 0..=(max.x - min.x) as usize {
                        tiles[index + dx] = chunk.get(local + dx).traversal_shape();
                    }
                }
            }
        }
        let mut map = Self {
            regions: Regions::default(),
            routes: Default::default(),
            bounds,
            tiles,
            revisions,
        };
        map.regions = Regions::build(&map);
        Ok(map)
    }

    /// Compares only the covered chunk-slices, with no IO or allocation.
    pub fn is_current(&self, store: &ChunkStore) -> bool {
        self.revisions
            .iter()
            .all(|&(p, revision)| store.walkability_revision(p) == revision)
    }

    /// Atomically replaces a stale snapshot. An error preserves the previous snapshot.
    pub fn refresh(
        &mut self,
        generator: &WorldGen,
        store: &mut ChunkStore,
    ) -> Result<bool, MapError> {
        if self.is_current(store) {
            return Ok(false);
        }
        *self = Self::build(generator, store, self.bounds)?;
        Ok(true)
    }

    /// Allocated payload of the two dense, per-tile vectors.
    pub fn dense_storage_bytes(&self) -> usize {
        self.tiles.capacity() * size_of::<Shape>() + self.regions.label_bytes()
    }

    pub fn bounds(&self) -> NavigationBounds {
        self.bounds
    }

    pub(crate) fn shape(&self, p: IVec3) -> Shape {
        if self.bounds.contains(p) {
            self.tiles[self.bounds.index(p)]
        } else {
            Shape::Solid
        }
    }

    pub fn is_walkable(&self, p: IVec3) -> bool {
        !matches!(self.shape(p), Shape::Open | Shape::Solid)
    }
}
