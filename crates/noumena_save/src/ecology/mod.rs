//! The format-2 ecology payload, in Postcard field order. Positions are absolute tile coordinates.
//! The tier view alone uses inclusive chunk coordinates, before its active margin.
pub mod v3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EcologyData {
    pub config: Config,
    pub habitat: Option<([i32; 2], [i32; 2])>,
    pub last_id: u64,
    pub animals_seeded: bool,
    pub plants: Vec<Plant>,
    pub animals: Vec<Animal>,
    pub view: Option<([i32; 3], [i32; 3])>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub habitat_side: u16,
    pub initial_plants: u32,
    pub initial_animals: u32,
    pub plants_per_chunk: u16,
    pub animals_per_chunk: u16,
    pub plant_interval: u16,
    pub growth_ticks: u16,
    pub mature_biomass: u16,
    pub lifespan: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            habitat_side: 32,
            initial_plants: 96,
            initial_animals: 16,
            plants_per_chunk: 256,
            animals_per_chunk: 32,
            plant_interval: 64,
            growth_ticks: 4,
            mature_biomass: 32,
            lifespan: 6144,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plant {
    pub id: u64,
    pub species: u8,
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
    pub species: u8,
    pub position: [i32; 3],
    pub hunger: u32,
    pub fatigue: u32,
    pub age_ticks: u32,
    pub reproduce_after: u64,
    pub activity: Activity,
    pub last_accounted: u64,
    pub next_update: u64,
}

/// Variant order is part of save format 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Activity {
    Wandering,
    Seeking(u64),
    Resting,
}
