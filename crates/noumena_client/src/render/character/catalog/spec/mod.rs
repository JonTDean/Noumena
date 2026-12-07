//! Action state definitions, layer modes, and serializable [`CharacterSpec`].

use super::{RaceId, Sex, races};
use noumena_mod_sdk::schema::PawnAction;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionState {
    #[default]
    Idle,
    Walk,
    Work,
    Sitting,
    Sleep,
    Attacking,
    Mining,
    Farming,
    Swimming,
    Flying,
    Running,
    Casting,
    Reading,
    Eating,
}

impl ActionState {
    pub const ALL: [Self; 14] = [
        Self::Idle,
        Self::Walk,
        Self::Running,
        Self::Work,
        Self::Mining,
        Self::Farming,
        Self::Attacking,
        Self::Casting,
        Self::Reading,
        Self::Eating,
        Self::Sitting,
        Self::Sleep,
        Self::Swimming,
        Self::Flying,
    ];

    #[must_use]
    pub const fn period(self) -> f32 {
        match self {
            Self::Idle => 2.0,
            Self::Walk => 0.8,
            Self::Work => 1.2,
            Self::Sitting => 3.2,
            Self::Sleep => 4.2,
            Self::Attacking => 1.0,
            Self::Mining => 1.3,
            Self::Farming | Self::Eating => 1.6,
            Self::Swimming => 1.4,
            Self::Flying => 1.1,
            Self::Running => 0.5,
            Self::Casting => 1.8,
            Self::Reading => 2.4,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Walk => "Walk",
            Self::Work => "Work",
            Self::Sitting => "Sit",
            Self::Sleep => "Sleep",
            Self::Attacking => "Attack",
            Self::Mining => "Mine",
            Self::Farming => "Farm",
            Self::Swimming => "Swim",
            Self::Flying => "Fly",
            Self::Running => "Run",
            Self::Casting => "Cast",
            Self::Reading => "Read",
            Self::Eating => "Eat",
        }
    }

    #[must_use]
    pub const fn from_pawn_action(action: PawnAction) -> Self {
        match action {
            PawnAction::Idle => Self::Idle,
            PawnAction::Walk => Self::Walk,
            PawnAction::Run => Self::Running,
            PawnAction::Work | PawnAction::Build => Self::Work,
            PawnAction::Mine => Self::Mining,
            PawnAction::Farm => Self::Farming,
            PawnAction::Attack => Self::Attacking,
            PawnAction::Cast => Self::Casting,
            PawnAction::Read => Self::Reading,
            PawnAction::Eat => Self::Eating,
            PawnAction::Sit => Self::Sitting,
            PawnAction::Sleep => Self::Sleep,
            PawnAction::Swim => Self::Swimming,
            PawnAction::Fly => Self::Flying,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LayerMode {
    #[default]
    All,
    Anatomy,
    Outfit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterSpec {
    pub race: RaceId,
    pub sex: Sex,
    pub colors: [[u8; 3]; 7],
    pub variants: BTreeMap<String, String>,
    pub outfit: BTreeMap<String, String>,
    pub parts: BTreeMap<String, bool>,
    pub swimming_tail: bool,
}

impl Default for CharacterSpec {
    fn default() -> Self {
        Self::for_race(RaceId::Human, Sex::Male)
    }
}

impl CharacterSpec {
    #[must_use]
    pub fn for_race(race: RaceId, sex: Sex) -> Self {
        Self {
            race,
            sex,
            colors: race.preset().colors,
            variants: BTreeMap::new(),
            outfit: BTreeMap::new(),
            parts: BTreeMap::new(),
            swimming_tail: false,
        }
    }

    #[must_use]
    pub fn preset(&self) -> &'static races::RacePreset {
        self.race.preset()
    }

    #[must_use]
    pub fn appearance_hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        let mix = |h: &mut u64, bytes: &[u8]| {
            for &b in bytes {
                *h ^= u64::from(b);
                *h = h.wrapping_mul(0x0100_0000_01b3);
            }
        };
        mix(
            &mut h,
            &[
                self.race as u8,
                self.sex as u8,
                u8::from(self.swimming_tail),
            ],
        );
        for c in &self.colors {
            mix(&mut h, c);
        }
        for (k, v) in &self.variants {
            mix(&mut h, k.as_bytes());
            mix(&mut h, &[0xff]);
            mix(&mut h, v.as_bytes());
        }
        for (k, v) in &self.outfit {
            mix(&mut h, k.as_bytes());
            mix(&mut h, &[0xfe]);
            mix(&mut h, v.as_bytes());
        }
        for (k, &v) in &self.parts {
            mix(&mut h, k.as_bytes());
            mix(&mut h, &[u8::from(v)]);
        }
        h
    }
}
