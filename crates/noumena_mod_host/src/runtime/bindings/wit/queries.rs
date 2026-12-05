use noumena_mod_sdk::{Bounds, Coord, PathOutcome, WorldInfo, guest::Event};
use wasmtime::component::{ComponentType, Lift, Lower};

#[derive(Clone, Copy, Debug, ComponentType, Lift, Lower)]
#[component(record)]
pub struct WitCoord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl From<Coord> for WitCoord {
    fn from(c: Coord) -> Self {
        Self {
            x: c.x,
            y: c.y,
            z: c.z,
        }
    }
}

impl From<WitCoord> for Coord {
    fn from(c: WitCoord) -> Self {
        Self {
            x: c.x,
            y: c.y,
            z: c.z,
        }
    }
}

#[derive(Clone, Copy, Debug, ComponentType, Lift, Lower)]
#[component(record)]
pub struct WitBounds {
    pub min: WitCoord,
    pub max: WitCoord,
}

impl From<Bounds> for WitBounds {
    fn from(b: Bounds) -> Self {
        Self {
            min: b.min.into(),
            max: b.max.into(),
        }
    }
}

impl From<WitBounds> for Bounds {
    fn from(b: WitBounds) -> Self {
        Self {
            min: b.min.into(),
            max: b.max.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitContext {
    pub seed: u64,
    pub tick: u64,
}

#[derive(Clone, Copy, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitWorldInfo {
    pub extent: WitBounds,
    pub habitat: Option<WitBounds>,
    pub active: Option<WitBounds>,
}

impl From<WorldInfo> for WitWorldInfo {
    fn from(w: WorldInfo) -> Self {
        Self {
            extent: w.extent.into(),
            habitat: w.habitat.map(Into::into),
            active: w.active.map(Into::into),
        }
    }
}

#[derive(Clone, Copy, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitWorldMetadata {
    pub definitions: u32,
    #[component(name = "plants-per-chunk")]
    pub plants_per_chunk: u16,
    #[component(name = "animals-per-chunk")]
    pub animals_per_chunk: u16,
    #[component(name = "last-entity")]
    pub last_entity: u64,
}

#[derive(Clone, Copy, Debug, ComponentType, Lift)]
#[component(record)]
pub struct WitQuery {
    pub component: u32,
    pub after: u64,
    pub limit: u32,
    pub due: Option<u64>,
    pub bounds: Option<WitBounds>,
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitBatch {
    pub bytes: Vec<u8>,
    pub next: Option<u64>,
}

#[derive(Clone, Copy, Debug, ComponentType, Lift)]
#[component(record)]
pub struct WitEventQuery {
    pub tick: u64,
    pub topic: Option<u32>,
    pub after: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitEvent {
    pub sequence: u32,
    pub topic: u32,
    pub payload: Vec<u8>,
}

impl From<Event> for WitEvent {
    fn from(e: Event) -> Self {
        Self {
            sequence: e.sequence,
            topic: e.topic,
            payload: e.payload,
        }
    }
}

#[repr(u8)]
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, ComponentType, Lift)]
#[component(enum)]
pub enum WitMembership {
    #[component(name = "all")]
    All,
    #[component(name = "edible")]
    Edible,
}

#[derive(Clone, Copy, Debug, ComponentType, Lift)]
#[component(record)]
pub struct WitSpatialQuery {
    pub component: u32,
    pub bounds: WitBounds,
    pub center: WitCoord,
    pub radius: u32,
    pub membership: WitMembership,
    pub after: Option<u64>,
    pub limit: u32,
}

#[derive(Clone, Copy, Debug, ComponentType, Lift)]
#[component(record)]
pub struct WitNeighborRequest {
    pub bounds: WitBounds,
    pub start: WitCoord,
}

#[derive(Clone, Copy, Debug, ComponentType, Lift)]
#[component(record)]
pub struct WitPathRequest {
    pub bounds: WitBounds,
    pub start: WitCoord,
    pub goal: WitCoord,
    #[component(name = "max-nodes")]
    pub max_nodes: u32,
    #[component(name = "max-steps")]
    pub max_steps: u32,
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(variant)]
pub enum WitPathOutcome {
    #[component(name = "found")]
    Found(Vec<WitCoord>),
    #[component(name = "unreachable")]
    Unreachable,
    #[component(name = "budget")]
    Budget,
}

impl From<PathOutcome> for WitPathOutcome {
    fn from(o: PathOutcome) -> Self {
        match o {
            PathOutcome::Found(steps) => Self::Found(steps.into_iter().map(Into::into).collect()),
            PathOutcome::Unreachable => Self::Unreachable,
            PathOutcome::Budget => Self::Budget,
        }
    }
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitReceipt {
    pub spawned: Vec<u64>,
}
