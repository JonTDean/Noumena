//! Format-3 ecology. Species use registry IDs. The shared allocator lives in the mod block.
use super::Activity;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EcologyData {
    pub config: Config,
    pub habitat: Option<([i32; 2], [i32; 2])>,
    pub animals_seeded: bool,
    pub plants: Vec<Plant>,
    pub animals: Vec<Animal>,
    pub view: Option<([i32; 3], [i32; 3])>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub habitat_side: u16,
    pub initial_plants: u32,
    pub initial_animals: u32,
    pub plants_per_chunk: u16,
    pub animals_per_chunk: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plant {
    pub id: u64,
    pub species: u32,
    pub position: [i32; 3],
    pub biomass: u16,
    pub age_ticks: u32,
    pub growth_remainder: u16,
    pub last_accounted: u64,
    pub next_update: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Animal {
    pub id: u64,
    pub species: u32,
    pub position: [i32; 3],
    pub hunger: u32,
    pub fatigue: u32,
    pub age_ticks: u32,
    pub reproduce_after: u64,
    pub activity: Activity,
    pub last_accounted: u64,
    pub next_update: u64,
}
