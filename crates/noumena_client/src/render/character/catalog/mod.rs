//! Core character rig enums, race presets, part IDs, and variant catalogs.

pub mod parts;
pub mod races;
pub mod spec;
pub mod variants;

pub use spec::{ActionState, CharacterSpec, LayerMode};

use noumena_mod_sdk::schema::Facing;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum RaceId {
    #[default]
    Human = 0,
    Elf = 1,
    Dwarf = 2,
    Lizardfolk = 3,
    Orc = 4,
    HalfOrc = 5,
    Halfling = 6,
    Gnome = 7,
    Giant = 8,
    Angel = 9,
    Demon = 10,
    Dragonfolk = 11,
    Merfolk = 12,
    BeastfolkDog = 13,
    BeastfolkCat = 14,
    ElementalEarth = 15,
    ElementalFire = 16,
    ElementalWater = 17,
}

impl RaceId {
    pub const ALL: [Self; 18] = [
        Self::Human,
        Self::Elf,
        Self::Dwarf,
        Self::Lizardfolk,
        Self::Orc,
        Self::HalfOrc,
        Self::Halfling,
        Self::Gnome,
        Self::Giant,
        Self::Angel,
        Self::Demon,
        Self::Dragonfolk,
        Self::Merfolk,
        Self::BeastfolkDog,
        Self::BeastfolkCat,
        Self::ElementalEarth,
        Self::ElementalFire,
        Self::ElementalWater,
    ];

    #[must_use]
    pub const fn preset(self) -> &'static races::RacePreset {
        &races::PRESETS[self as usize]
    }

    #[must_use]
    pub const fn id(self) -> &'static str {
        self.preset().id
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        self.preset().label
    }

    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.id() == id)
    }

    #[must_use]
    pub const fn cycle(self, delta: isize) -> Self {
        let len = Self::ALL.len() as isize;
        Self::ALL[(self as isize + delta).rem_euclid(len) as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sex {
    #[default]
    Male,
    Female,
}

impl Sex {
    #[must_use]
    pub const fn shoulders(self) -> f32 {
        match self {
            Self::Male => 1.12,
            Self::Female => 0.92,
        }
    }

    #[must_use]
    pub const fn hips(self) -> f32 {
        match self {
            Self::Male => 0.91,
            Self::Female => 1.12,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Male => "Male",
            Self::Female => "Female",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Male => Self::Female,
            Self::Female => Self::Male,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Direction {
    #[default]
    South,
    East,
    North,
    West,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::South, Self::East, Self::North, Self::West];

    #[must_use]
    pub const fn from_facing(facing: Facing) -> Self {
        match facing {
            Facing::South => Self::South,
            Facing::East => Self::East,
            Facing::North => Self::North,
            Facing::West => Self::West,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::South => "S",
            Self::East => "E",
            Self::North => "N",
            Self::West => "W",
        }
    }
}
