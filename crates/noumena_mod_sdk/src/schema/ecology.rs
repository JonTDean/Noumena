//! The engine's plant and animal records, as mods read and write them. Before a batch commits,
//! the engine checks every record it writes: its `position` must lie in the world's habitat
//! (`WorldInfo::habitat`), it must be accounted no later than the tick writing it and fall due
//! only after it (`last_accounted <= tick < next_update`), and no two plants may share a tile.
//! On the final executable tick only, next_update may equal u64::MAX: the world cannot tick again.
//! Before the final tick a record due this tick cannot be rewritten as due this tick: move its deadline on. A batch
//! breaking a rule commits nothing and faults its system with `InvalidTransition`; before the
//! world has a habitat, plant and animal writes are `Unavailable`.
use crate::{Coord, EntityId, HostError, HostResult, SpeciesId, abi::Reader};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plant {
    pub species: SpeciesId,
    /// Inside the habitat; one plant to a tile.
    pub position: Coord,
    pub biomass: u16,
    pub age_ticks: u32,
    pub growth_remainder: u16,
    /// The tick its state was last brought up to, no later than the tick writing it.
    pub last_accounted: u64,
    /// The tick the engine next updates it, after the tick writing it.
    pub next_update: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animal {
    pub species: SpeciesId,
    /// Inside the habitat.
    pub position: Coord,
    pub hunger: u32,
    pub fatigue: u32,
    pub age_ticks: u32,
    pub reproduce_after: u64,
    pub activity: Activity,
    /// The tick its state was last brought up to, no later than the tick writing it.
    pub last_accounted: u64,
    /// The tick the engine next updates it, after the tick writing it.
    pub next_update: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Wandering,
    /// A previously issued entity of any kind. The target may have since despawned.
    Seeking(EntityId),
    Resting,
}

struct Fields<const N: usize> {
    bytes: [u8; N],
    end: usize,
}
impl<const N: usize> Fields<N> {
    fn start(species: SpeciesId, position: Coord) -> Self {
        let mut fields = Self {
            bytes: [0; N],
            end: 0,
        };
        fields.put(species.0.to_le_bytes());
        for axis in [position.x, position.y, position.z] {
            fields.put(axis.to_le_bytes());
        }
        fields
    }
    fn put<const M: usize>(&mut self, value: [u8; M]) {
        self.bytes[self.end..self.end + M].copy_from_slice(&value);
        self.end += M;
    }
    fn finish(mut self, last: u64, next: u64) -> [u8; N] {
        self.put(last.to_le_bytes());
        self.put(next.to_le_bytes());
        debug_assert_eq!(self.end, N);
        self.bytes
    }
}
impl Plant {
    pub fn encode(&self) -> [u8; 40] {
        let mut f = Fields::start(self.species, self.position);
        f.put(self.biomass.to_le_bytes());
        f.put(self.age_ticks.to_le_bytes());
        f.put(self.growth_remainder.to_le_bytes());
        f.finish(self.last_accounted, self.next_update)
    }
    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = Reader(bytes);
        let value = Self {
            species: SpeciesId(r.u32()?),
            position: r.coord()?,
            biomass: u16::from_le_bytes(r.array()?),
            age_ticks: r.u32()?,
            growth_remainder: u16::from_le_bytes(r.array()?),
            last_accounted: u64::from_le_bytes(r.array()?),
            next_update: u64::from_le_bytes(r.array()?),
        };
        r.end()?;
        Ok(value)
    }
}
impl Animal {
    pub fn encode(&self) -> HostResult<[u8; 61]> {
        let mut f = Fields::start(self.species, self.position);
        for value in [self.hunger, self.fatigue, self.age_ticks] {
            f.put(value.to_le_bytes());
        }
        f.put(self.reproduce_after.to_le_bytes());
        let (tag, target) = match self.activity {
            Activity::Wandering => (0, 0),
            Activity::Seeking(id) => (1, EntityId::new(id.get())?.get()),
            Activity::Resting => (2, 0),
        };
        f.put([tag]);
        f.put(target.to_le_bytes());
        Ok(f.finish(self.last_accounted, self.next_update))
    }
    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = Reader(bytes);
        let value = Self {
            species: SpeciesId(r.u32()?),
            position: r.coord()?,
            hunger: r.u32()?,
            fatigue: r.u32()?,
            age_ticks: r.u32()?,
            reproduce_after: u64::from_le_bytes(r.array()?),
            activity: match (r.array::<1>()?[0], u64::from_le_bytes(r.array()?)) {
                (0, 0) => Activity::Wandering,
                (1, id) => Activity::Seeking(EntityId::new(id)?),
                (2, 0) => Activity::Resting,
                _ => return Err(HostError::malformed("animal activity or inactive target")),
            },
            last_accounted: u64::from_le_bytes(r.array()?),
            next_update: u64::from_le_bytes(r.array()?),
        };
        r.end()?;
        Ok(value)
    }
}
