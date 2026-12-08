//! v0.7 Many-worlds schema: gate states, discovered words, background-tier colony summaries,
//! inter-world travel manifests, and `NW01` world commands.

#[path = "worlds_codec.rs"]
mod codec;

pub use codec::{
    WORLD_CMD_MAGIC, WORLD_REC_MAGIC, decode_world_command, decode_world_record,
    encode_world_command, encode_world_record,
};

/// Stable numeric identifier for one world in a multi-world atlas (`0` is the home origin world).
pub const HOME_WORLD_ID: u32 = 0;

/// Progression state of the colony's inter-world Gate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum GateState {
    #[default]
    Unresearched = 0,
    Researched = 1,
    UnderConstruction = 2,
    Active = 3,
}

impl GateState {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Unresearched),
            1 => Some(Self::Researched),
            2 => Some(Self::UnderConstruction),
            3 => Some(Self::Active),
            _ => None,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unresearched => "Unresearched",
            Self::Researched => "Researched",
            Self::UnderConstruction => "Building",
            Self::Active => "Active",
        }
    }
}

/// Compact aggregate state of a world simulated in the **background** detail tier.
/// Every simulation system degrades into one of these deterministic aggregate fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackgroundWorldRecord {
    pub world_id: u32,
    pub seed: u64,
    pub words: Vec<String>,
    pub focused: bool,
    pub last_tick: u64,
    pub danger_level: u8,
    pub temp_offset: i8,
    pub moisture_offset: i16,
    pub ore_permille: u16,
    /// Aggregate plant biomass units (logistic growth in background tier).
    pub plant_biomass: u32,
    /// Aggregate grazing/wildlife population (carrying-capacity coupled to biomass).
    pub animal_pop: u32,
    /// Number of colonists stationed in this world.
    pub pawn_count: u32,
    /// Colony stockpiles accumulated while living in background or active mode.
    pub food_stock: u32,
    pub wood_stock: u32,
    pub stone_stock: u32,
    pub ore_stock: u32,
    /// Colony morale (`0..=100`).
    pub morale: u8,
    /// Deterministic state hash commitment for cross-save/resume verification.
    pub state_hash: u64,
}

impl BackgroundWorldRecord {
    #[must_use]
    pub fn home(seed: u64) -> Self {
        Self {
            world_id: HOME_WORLD_ID,
            seed,
            words: vec!["hearth".into()],
            focused: true,
            last_tick: 0,
            danger_level: 2,
            temp_offset: 0,
            moisture_offset: 0,
            ore_permille: 1000,
            plant_biomass: 12_000,
            animal_pop: 800,
            pawn_count: 0,
            food_stock: 200,
            wood_stock: 150,
            stone_stock: 100,
            ore_stock: 40,
            morale: 75,
            state_hash: seed,
        }
    }
}

/// Cargo & colonists transferred through an Active Gate between worlds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TravelManifest {
    pub from_world: u32,
    pub to_world: u32,
    pub pawns: u32,
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub ore: u32,
}

/// Player or mod commands driving Gate research, word discovery, world opening, and travel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldCommand {
    ResearchGate { progress: u16 },
    BuildGate { stone_spent: u32, ore_spent: u32 },
    DiscoverWord { word: String },
    OpenWorld { words: Vec<String> },
    Travel(TravelManifest),
    FocusWorld { world_id: u32 },
}
