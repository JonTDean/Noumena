//! Public v0.5 event kind and emergent-causality enums.

/// Built-in and mod-extensible world event categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    Drought,
    Wildfire,
    Rainstorm,
    Heatwave,
    ColdSnap,
    Blight,
    Plague,
    AnimalMigration,
    FoodShortage,
    Custom(u16),
}

impl EventKind {
    #[must_use]
    pub const fn to_tag(self) -> (u8, u16) {
        match self {
            Self::Drought => (0, 0),
            Self::Wildfire => (1, 0),
            Self::Rainstorm => (2, 0),
            Self::Heatwave => (3, 0),
            Self::ColdSnap => (4, 0),
            Self::Blight => (5, 0),
            Self::Plague => (6, 0),
            Self::AnimalMigration => (7, 0),
            Self::FoodShortage => (8, 0),
            Self::Custom(id) => (255, id),
        }
    }

    #[must_use]
    pub const fn from_tag(tag: u8, custom: u16) -> Option<Self> {
        Some(match tag {
            0 => Self::Drought,
            1 => Self::Wildfire,
            2 => Self::Rainstorm,
            3 => Self::Heatwave,
            4 => Self::ColdSnap,
            5 => Self::Blight,
            6 => Self::Plague,
            7 => Self::AnimalMigration,
            8 => Self::FoodShortage,
            255 => Self::Custom(custom),
            _ => return None,
        })
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Drought => "Drought",
            Self::Wildfire => "Wildfire",
            Self::Rainstorm => "Rainstorm",
            Self::Heatwave => "Heatwave",
            Self::ColdSnap => "Cold Snap",
            Self::Blight => "Crop Blight",
            Self::Plague => "Fever Plague",
            Self::AnimalMigration => "Animal Migration",
            Self::FoodShortage => "Food Shortage",
            Self::Custom(_) => "Mod Event",
        }
    }
}

/// Origin of an active event, tracking emergent consequence chains.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EventCause {
    Director = 0,
    EmergentDrought = 1,
    EmergentWildfire = 2,
    EmergentMigration = 3,
    EmergentContagion = 4,
    PlayerOrMod = 5,
}

impl EventCause {
    #[must_use]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        Some(match raw {
            0 => Self::Director,
            1 => Self::EmergentDrought,
            2 => Self::EmergentWildfire,
            3 => Self::EmergentMigration,
            4 => Self::EmergentContagion,
            5 => Self::PlayerOrMod,
            _ => return None,
        })
    }
}
