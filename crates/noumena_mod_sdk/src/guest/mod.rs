mod edges;
pub use edges::{EdgeMask, NeighborRequest};
#[cfg(feature = "guest")]
pub mod bindings;
#[cfg(feature = "guest")]
pub mod bridge;
pub mod checks;
use crate::{
    abi::Command,
    schema::{Definition, DefinitionKey, Draw, InputEvent, Instance},
    *,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldInfo {
    pub extent: Bounds,
    /// The ecology's habitat on every level, once established. Every plant and animal lies in
    /// it, and a batch writing one outside it is refused.
    pub habitat: Option<Bounds>,
    pub active: Option<Bounds>,
}
/// Live world settings and shared allocation, visible while planning and executing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldMetadata {
    /// Exclusive upper bound on definition IDs. Private and unmapped definitions return absent.
    pub definitions: u32,
    pub plants_per_chunk: u16,
    pub animals_per_chunk: u16,
    /// Most recently issued ID including staged spawns. Zero before any spawn.
    pub last_entity: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventQuery {
    pub tick: u64,
    pub topic: Option<u32>,
    pub after: u32,
    pub limit: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub sequence: u32,
    pub topic: u32,
    pub payload: Vec<u8>,
}
/// Which of a component's records a spatial query finds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Membership {
    All,
    /// Plants holding food, biomass above zero; only for a plant-kind component.
    Edible,
}
/// The records of a plant- or animal-kind component's species near a place: see [`Host::spatial`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpatialQuery {
    pub component: ComponentId,
    /// Half-open on every axis, and not empty.
    pub bounds: Bounds,
    /// With `radius`, a closed sphere: a record exactly `radius` from `center` is inside.
    pub center: Coord,
    pub radius: u32,
    pub membership: Membership,
    /// Absent on the first page, otherwise the last emitted positive identity.
    pub after: Option<EntityId>,
    /// Positive; the limits of one spatial call must sum to at most [`crate::abi::MAX_RECORDS`].
    pub limit: u32,
}
impl SpatialQuery {
    /// Checked exclusive lower bound for the spatial index scan.
    pub fn after_bound(&self) -> HostResult<std::ops::Bound<EntityId>> {
        use std::ops::Bound::{Excluded, Unbounded};
        match self.after {
            None => Ok(Unbounded),
            Some(id) => EntityId::new(id.get()).map(Excluded),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathRequest {
    pub bounds: Bounds,
    pub start: Coord,
    pub goal: Coord,
    pub max_nodes: u32,
    pub max_steps: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathOutcome {
    Found(Vec<Coord>),
    Unreachable,
    Budget,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub spawned: Vec<EntityId>,
}

/// Phase-safe native planning. Implementations may meter these shared reads.
pub trait PlanHost {
    fn context(&self) -> HostResult<Context>;
    fn world(&self) -> HostResult<WorldInfo>;
    fn world_metadata(&self) -> HostResult<WorldMetadata> {
        Err(HostError::new(
            FaultCode::Unavailable,
            "world metadata unavailable",
        ))
    }
    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>>;
    fn query(&self, query: Query) -> HostResult<Batch>;
}
pub trait Host: PlanHost {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>>;
    /// The packed tile at each of `positions` (see [`Command::Terrain`]), as the invocation's own
    /// submitted batches leave it over the committed terrain. Every position must lie in a chunk
    /// of the system's footprint, else the read faults with `Footprint`; outside a planned
    /// tick's run, as a package initializes, terrain is `Unavailable`. At most
    /// [`crate::abi::MAX_RECORDS`] positions a call.
    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>>;
    /// For each of `queries`, a page of the records of species bound to its plant- or
    /// animal-kind component inside both its sphere and its bounds, in ID order after its
    /// cursor, as the invocation's own submitted batches leave them over the committed records.
    /// A batch's `next` is present only while more records remain. Every bucket probed and
    /// every record examined counts toward the work allowed one call, one system's invocation
    /// and all systems in a tick (1,048,576, 268,435,456 and 536,870,912 visits). A component
    /// that holds no places (`InvalidId`), edible animals or empty bounds (`Malformed`), more
    /// than [`crate::abi::MAX_RECORDS`] queries, a limit of zero or limits past that many records
    /// in all, or work past a cap (`Limit`) faults the system, as any refused call does.
    fn spatial(&self, queries: &[SpatialQuery]) -> HostResult<Vec<Batch>>;
    /// For each of `requests`, a route from its start to its goal through its bounds, over the
    /// terrain as the invocation's own submitted batches leave it: `Found`, with the steps after
    /// the start and at most `max_steps` of them; `Budget`, when the search would expand more
    /// than `max_nodes` regions and tiles; or `Unreachable`, when an endpoint cannot be stood on
    /// or no route joins them. Each request's bounds must hold a tile, at most 1,048,576 of
    /// them, and both endpoints, and lie in chunks of the system's footprint. The first search
    /// of a domain at each terrain generation, which each terrain write starts, charges its
    /// tiles to the system's invocation and to the tick (33,554,432 and 67,108,864 tiles), and
    /// builds its map within 64 MiB. The invocation holds at most 192 MiB of maps, giving up
    /// the oldest first, and a map given up is charged again when it is next searched. Empty
    /// bounds or an endpoint outside them (`Malformed`), more than
    /// [`crate::abi::MAX_PATHS`] requests, `max_nodes` past [`crate::abi::MAX_PATH_NODES`],
    /// `max_steps` past [`crate::abi::MAX_PATH_STEPS`], too many tiles or a cap passed
    /// (`Limit`), or bounds outside the footprint (`Footprint`) fault the system, as any refused
    /// call does. Every request is checked before any is served, each one's form and tiles
    /// before any one's bounds against the footprint: a call with a malformed request faults
    /// `Malformed` though another lies outside the footprint. A cap a later request passes
    /// faults the call once earlier requests' tiles are charged, and those charges stand. A map
    /// the engine cannot build for another reason refuses the call as `Unavailable`. As a
    /// package initializes, paths are `Unavailable`.
    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>>;
    /// Direct legal edges from each position. At most 4,096 fixed-width masks per call.
    /// Uses the same admitted domains, terrain overlay and logical map budget as paths.
    fn neighbors(&self, _: &[NeighborRequest]) -> HostResult<Vec<EdgeMask>> {
        Err(HostError::new(
            FaultCode::Unavailable,
            "navigation neighbors unavailable",
        ))
    }
    fn random(&self, stream: u64, counter: u64) -> HostResult<u64>;
    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt>;
}
pub trait MigrationHost: PlanHost {
    /// Only puts/removals of the package's owned schemas during candidate load.
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()>;
}
pub trait Rule {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>>;
    fn plan(&self, host: &dyn PlanHost, system: &str, state: &[u8]) -> HostResult<Vec<Chunk>>;
    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>>;
    fn migrate(
        &self,
        host: &mut dyn MigrationHost,
        from: u32,
        to: u32,
        state: &[u8],
    ) -> HostResult<Vec<u8>>;
}
pub trait ClientRule {
    fn present(
        &self,
        tick: u64,
        instances: &[Instance],
        input: &[InputEvent],
    ) -> HostResult<Vec<Draw>>;
}
