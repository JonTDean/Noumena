use crate::{FaultCode, HostError, HostResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(u64);
impl EntityId {
    /// Exclusive lower bound for the first page. Never an issued identity.
    pub const START: Self = Self(0);
    #[inline]
    pub fn new(raw: u64) -> HostResult<Self> {
        if raw == 0 {
            Err(HostError::new(FaultCode::InvalidId, "zero entity identity"))
        } else {
            Ok(Self(raw))
        }
    }
    pub const fn get(self) -> u64 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComponentId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpeciesId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Chunk {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
/// Half-open tile bounds, including min and excluding max on each axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub min: Coord,
    pub max: Coord,
}
impl Bounds {
    /// Whether `position` lies within these bounds.
    pub const fn contains(&self, position: Coord) -> bool {
        let (min, max, p) = (self.min, self.max, position);
        p.x >= min.x && p.x < max.x && p.y >= min.y && p.y < max.y && p.z >= min.z && p.z < max.z
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub seed: u64,
    pub tick: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Query {
    pub component: ComponentId,
    pub after: EntityId,
    pub limit: u32,
    pub due: Option<u64>,
    pub bounds: Option<Bounds>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub bytes: Vec<u8>,
    pub next: Option<EntityId>,
}

impl Query {
    pub fn validate(&self) -> HostResult<()> {
        if self.limit == 0 || self.limit as usize > crate::abi::MAX_RECORDS {
            return Err(HostError::limit("query limit"));
        }
        if let Some(Bounds { min, max }) = self.bounds
            && (min.x >= max.x || min.y >= max.y || min.z >= max.z)
        {
            return Err(HostError::malformed("empty query bounds"));
        }
        Ok(())
    }
}
