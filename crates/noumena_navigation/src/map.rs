mod bounds;
mod edges;
mod meter;
use crate::regions::Regions;
pub(crate) use edges::CARDINAL;
pub(crate) use meter::{Charged, Meter};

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
    /// The bytes the map holds and held at most as it was built, as its meter charged them.
    bytes: (usize, usize),
    /// The bytes it was built within, and whether any staged shape stood in for a committed one.
    limit: usize,
    overlaid: bool,
}

impl NavigationMap {
    pub fn build(
        generator: &WorldGen,
        store: &mut ChunkStore,
        bounds: NavigationBounds,
    ) -> Result<Self, MapError> {
        Self::build_within(generator, store, bounds, &|_| None, usize::MAX)
    }

    /// Builds the map of `bounds` as `staged` shapes would leave the committed terrain, holding
    /// at most `limit` bytes as it is built. The staged shape at a position, if any, stands in
    /// for the committed one; the map's revisions are still the committed terrain's. The limit
    /// is the map's alone: chunks the store decompresses or generates for it stay in the store,
    /// outside it.
    pub fn build_within(
        generator: &WorldGen,
        store: &mut ChunkStore,
        bounds: NavigationBounds,
        staged: &dyn Fn(IVec3) -> Option<Shape>,
        limit: usize,
    ) -> Result<Self, MapError> {
        if !generator.in_world(bounds.max) {
            return Err(MapError::OutsideWorld);
        }
        let mut meter = Meter::new(limit);
        meter.hold::<Shape>(bounds.volume())?;
        store.prepare_chunks(bounds.required_chunks())?;
        let mut tiles = vec![Shape::Solid; bounds.volume()];
        let (mut revisions, mut overlaid) = (Vec::new(), false);
        for coord in bounds.required_chunks() {
            let (min, max) = bounds.chunk_tiles(coord);
            for z in min.z..=max.z {
                let pos = IVec3::new(min.x, min.y, z);
                meter.push(&mut revisions, (pos, store.walkability_revision(pos)))?;
            }
            let chunk = store.try_chunk(generator, coord)?;
            for z in min.z..=max.z {
                for y in min.y..=max.y {
                    let row = IVec3::new(min.x, y, z);
                    let index = bounds.index(row);
                    let local = ChunkCoord::local_index(row);
                    for dx in 0..=(max.x - min.x) as usize {
                        let shape = staged(row + IVec3::X * dx as i32);
                        overlaid |= shape.is_some();
                        let committed = || chunk.get(local + dx).traversal_shape();
                        tiles[index + dx] = shape.unwrap_or_else(committed);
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
            bytes: (0, 0),
            limit,
            overlaid,
        };
        map.regions = Regions::build(&map, &mut meter)?;
        map.bytes = meter.bytes();
        Ok(map)
    }

    /// The bytes the map holds, as its meter charged them: the same for the same terrain on
    /// every platform. They leave out the routes it remembers, which only
    /// [`Self::find_path_with_budget`] adds: a map held to a limit is searched with
    /// [`Self::search`], which remembers none.
    pub fn logical_bytes(&self) -> usize {
        self.bytes.0
    }

    /// The most bytes the map held at once as it was built, as its meter charged them.
    pub fn peak_bytes(&self) -> usize {
        self.bytes.1
    }

    /// Whether the map is the committed terrain's as it stands, which a map any staged shape
    /// stood in for never is. Compares only the covered chunk-slices, with no IO or allocation.
    pub fn is_current(&self, store: &ChunkStore) -> bool {
        let mut revisions = self.revisions.iter();
        !self.overlaid && revisions.all(|&(p, revision)| store.walkability_revision(p) == revision)
    }

    /// Atomically replaces a stale snapshot with the committed terrain's map, built within the
    /// limit this one was. An error preserves the previous snapshot.
    pub fn refresh(
        &mut self,
        generator: &WorldGen,
        store: &mut ChunkStore,
    ) -> Result<bool, MapError> {
        if self.is_current(store) {
            return Ok(false);
        }
        *self = Self::build_within(generator, store, self.bounds, &|_| None, self.limit)?;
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
