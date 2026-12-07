//! New Game origin, calling, focus, and step enums for the SessionCharter.

pub mod preview;
pub mod roster;
pub mod site;
pub(crate) mod wizard;

pub use roster::{FounderUnit, SessionCharter, generate_roster};

pub fn apply_calling_attire(spec: &mut crate::render::character::CharacterSpec, calling: Calling) {
    let (chest, waist, cloak) = match calling {
        Calling::Wayfarer => ("quilted-jacket", "leather-belt", "short-cape"),
        Calling::Stonewright => ("leather-jerkin", "leather-belt", "leather-harness"),
        Calling::Arcanist => ("rune-stitched", "rune-girdle", "rune-cloak"),
        Calling::Forager => ("linen-tunic", "cloth-belt", "open-mantle"),
        Calling::Warden => ("scale-armor", "plate-faulds", "chain-mantle"),
    };
    spec.outfit.insert("chest".into(), chest.into());
    spec.outfit.insert("waist".into(), waist.into());
    spec.outfit.insert("upper_back".into(), cloak.into());
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlayOrigin {
    #[default]
    LoneFounder,
    ColonyCharter,
    WorldSurvey,
}

impl PlayOrigin {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::LoneFounder => "Lone Founder (1 Hero)",
            Self::ColonyCharter => "Colony Charter (Company)",
            Self::WorldSurvey => "World Survey (Observer)",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlMode {
    #[default]
    Avatar,
    Colony,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NewGameStep {
    #[default]
    Origin,
    WorldSite,
    Roster,
    Manifest,
}

impl NewGameStep {
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Origin => Self::WorldSite,
            Self::WorldSite => Self::Roster,
            Self::Roster | Self::Manifest => Self::Manifest,
        }
    }

    #[must_use]
    pub const fn prev(self) -> Option<Self> {
        match self {
            Self::Origin => None,
            Self::WorldSite => Some(Self::Origin),
            Self::Roster => Some(Self::WorldSite),
            Self::Manifest => Some(Self::Roster),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Calling {
    #[default]
    Wayfarer,
    Stonewright,
    Arcanist,
    Forager,
    Warden,
}

impl Calling {
    pub const ALL: [Self; 5] = [
        Self::Wayfarer,
        Self::Stonewright,
        Self::Arcanist,
        Self::Forager,
        Self::Warden,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Wayfarer => "Wayfarer",
            Self::Stonewright => "Stonewright",
            Self::Arcanist => "Arcanist",
            Self::Forager => "Forager",
            Self::Warden => "Warden",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CharterFocus {
    #[default]
    SettlersVanguard,
    DeepDelvers,
    AutomatedOutpost,
}

impl CharterFocus {
    #[must_use]
    pub const fn count(self) -> usize {
        match self {
            Self::SettlersVanguard => 4,
            Self::DeepDelvers => 3,
            Self::AutomatedOutpost => 5,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SettlersVanguard => "Vanguard (4)",
            Self::DeepDelvers => "Deep Delvers (3)",
            Self::AutomatedOutpost => "Outpost (5)",
        }
    }
}
