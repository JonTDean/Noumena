//! Format-3 state persisted independently of the engine and guest runtime.
pub(crate) mod decode;
use serde::{Deserialize, Serialize};

/// Fixed framing bound checked before allocating the block. Includes up to 256 MiB charged
/// components, 64 MiB package states, two 4 MiB event windows, names and framing.
pub const MAX_ENVELOPE_BYTES: u32 = 512 << 20;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub packages: Vec<Package>,
    /// Name at each stable runtime ID (append-only on candidate migration).
    pub names: Vec<String>,
    /// Active system IDs in canonical order and optional (fault code, tick).
    pub systems: Vec<(String, Option<(u32, u64)>)>,
    pub last_id: u64,
    pub records: Vec<Row>,
    /// Each retained tick's events in sequence order (sequence starts at one).
    pub events: Vec<(u64, Vec<Event>)>,
    pub grass_override: Option<GrassSettings>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub version: String,
    pub content: u128,
    pub state_schema: u32,
    /// Only packages with authoritative rules own opaque state.
    pub state: Option<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub component: u32,
    pub entity: u64,
    pub payload: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub topic: u32,
    pub payload: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrassSettings {
    pub plant_interval: u16,
    pub growth_ticks: u16,
    pub mature_biomass: u16,
    pub lifespan: u32,
}
