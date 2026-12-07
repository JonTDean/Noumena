use bevy_math::IVec3;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, CodecError, WorldGen};
use std::fmt;

/// An inclusive, world-clipped navigation box. All waypoints and traversed shaft cells stay inside.
/// Consequently the complete chunk footprint also covers every edge and support read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NavigationBounds {
    pub(crate) min: IVec3,
    pub(crate) max: IVec3,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapError {
    EmptyBounds,
    TooLarge,
    OutsideWorld,
    Terrain(CodecError),
    /// Building the map would hold more than its memory limit.
    Memory,
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBounds => f.write_str("navigation bounds have no in-world tiles"),
            Self::TooLarge => f.write_str("navigation box exceeds its tile limit"),
            Self::OutsideWorld => f.write_str("navigation bounds exceed this world"),
            Self::Terrain(e) => write!(f, "navigation terrain read failed: {e}"),
            Self::Memory => f.write_str("navigation map exceeds its memory limit"),
        }
    }
}
impl std::error::Error for MapError {}
impl From<CodecError> for MapError {
    fn from(e: CodecError) -> Self {
        Self::Terrain(e)
    }
}

impl NavigationBounds {
    /// Maximum dense snapshot size. Callers partition larger habitats into bounded local domains.
    pub const MAX_TILES: usize = 1 << 20;

    pub fn clipped(generator: &WorldGen, min: IVec3, max: IVec3) -> Result<Self, MapError> {
        let c = &generator.config;
        let extent = IVec3::new(c.width as i32, c.depth as i32, c.levels as i32);
        let min = min.max(IVec3::ZERO);
        let max = max.min(extent - IVec3::ONE);
        if !min.cmple(max).all() {
            return Err(MapError::EmptyBounds);
        }
        let dimensions = (max - min + IVec3::ONE).to_array();
        if dimensions.map(i128::from).iter().product::<i128>() > Self::MAX_TILES as i128 {
            return Err(MapError::TooLarge);
        }
        Ok(Self { min, max })
    }

    pub fn contains(self, p: IVec3) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all()
    }

    /// Complete pre-tick demand, including landing and intervening cells for all legal drops.
    pub fn required_chunks(self) -> impl Iterator<Item = ChunkCoord> {
        let a = ChunkCoord::of(self.min).0;
        let b = ChunkCoord::of(self.max).0;
        (a.z..=b.z).flat_map(move |z| {
            (a.y..=b.y).flat_map(move |y| (a.x..=b.x).map(move |x| ChunkCoord(IVec3::new(x, y, z))))
        })
    }

    pub(crate) fn positions(self) -> impl Iterator<Item = IVec3> {
        (self.min.z..=self.max.z).flat_map(move |z| {
            (self.min.y..=self.max.y)
                .flat_map(move |y| (self.min.x..=self.max.x).map(move |x| IVec3::new(x, y, z)))
        })
    }

    /// The tiles the domain holds.
    pub fn volume(self) -> usize {
        (self.max - self.min + IVec3::ONE).element_product() as usize
    }
    pub(crate) fn index(self, p: IVec3) -> usize {
        let size = self.max - self.min + IVec3::ONE;
        let q = p - self.min;
        ((q.z * size.y + q.y) * size.x + q.x) as usize
    }

    pub(super) fn chunk_tiles(self, c: ChunkCoord) -> (IVec3, IVec3) {
        let origin = c.origin();
        let size = IVec3::new(CHUNK_SIZE_XY, CHUNK_SIZE_XY, CHUNK_SIZE_Z);
        (
            self.min.max(origin),
            self.max.min(origin + size - IVec3::ONE),
        )
    }
}
