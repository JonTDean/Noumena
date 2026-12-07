//! Founding unit definitions, seeded roster generation, and SessionCharter resource.

use bevy::prelude::*;
use noumena_world::WorldConfig;

use super::site::{self, EmbarkSite};
use super::{Calling, CharterFocus, ControlMode, NewGameStep, PlayOrigin};
use crate::menu::actions::seed_from_text;
use crate::render::character::{CharacterSpec, RaceId, Sex};

const NAMES: [&str; 12] = [
    "Alden", "Maren", "Torin", "Sera", "Bram", "Elara", "Kael", "Oswin", "Vesper", "Nadia",
    "Rowan", "Tamsin",
];
const TRAITS: [&str; 6] = [
    "Steadfast",
    "Keen Surveyor",
    "Iron-Lunged",
    "Botanical Eye",
    "Swift-Footed",
    "Runic Focus",
];

#[derive(Clone, Debug, PartialEq)]
pub struct FounderUnit {
    pub name: String,
    pub calling: Calling,
    pub is_hero: bool,
    pub mining: u8,
    pub craft: u8,
    pub logistics: u8,
    pub foraging: u8,
    pub trait_name: &'static str,
    pub health_pct: u8,
    pub stamina_pct: u8,
    pub mood_pct: u8,
    pub appearance: CharacterSpec,
}

#[derive(Resource, Clone, Debug)]
pub struct SessionCharter {
    pub step: NewGameStep,
    pub origin: PlayOrigin,
    pub focus: CharterFocus,
    pub control_mode: ControlMode,
    pub roster: Vec<FounderUnit>,
    pub selected_idx: usize,
    pub avatar_idx: usize,
    pub roster_nonce: u64,
    pub site_nonce: u64,
    pub embark_site: Option<EmbarkSite>,
    pub pending_embark: Option<IVec3>,
    pub preview_dirty: bool,
}

impl Default for SessionCharter {
    fn default() -> Self {
        let mut s = Self {
            step: NewGameStep::Origin,
            origin: PlayOrigin::LoneFounder,
            focus: CharterFocus::SettlersVanguard,
            control_mode: ControlMode::Avatar,
            roster: Vec::new(),
            selected_idx: 0,
            avatar_idx: 0,
            roster_nonce: 0,
            site_nonce: 0,
            embark_site: None,
            pending_embark: None,
            preview_dirty: true,
        };
        s.rebuild_roster("verdanthallow");
        s
    }
}

impl SessionCharter {
    pub fn rebuild_roster(&mut self, seed_word: &str) {
        self.roster = generate_roster(self.origin, self.focus, seed_word, self.roster_nonce);
        self.selected_idx = 0;
        self.avatar_idx = self.roster.iter().position(|u| u.is_hero).unwrap_or(0);
    }

    pub fn refresh_embark_site(&mut self, seed_word: &str, config: &WorldConfig) {
        let seed = seed_from_text(seed_word);
        self.embark_site = Some(site::pick_embark_site(seed, config, self.site_nonce));
        self.preview_dirty = true;
    }

    #[must_use]
    pub fn active_unit(&self) -> Option<&FounderUnit> {
        let idx = match self.control_mode {
            ControlMode::Avatar => self.avatar_idx,
            ControlMode::Colony => self.selected_idx,
        };
        self.roster.get(idx).or_else(|| self.roster.first())
    }

    pub fn toggle_control_mode(&mut self) {
        if self.roster.is_empty() {
            self.control_mode = ControlMode::Colony;
            return;
        }
        self.control_mode = match self.control_mode {
            ControlMode::Avatar => ControlMode::Colony,
            ControlMode::Colony => {
                self.avatar_idx = self.selected_idx.min(self.roster.len() - 1);
                ControlMode::Avatar
            }
        };
    }
}

#[must_use]
pub fn generate_roster(
    origin: PlayOrigin,
    focus: CharterFocus,
    seed_word: &str,
    nonce: u64,
) -> Vec<FounderUnit> {
    let count = match origin {
        PlayOrigin::WorldSurvey => 0,
        PlayOrigin::LoneFounder => 1,
        PlayOrigin::ColonyCharter => focus.count(),
    };
    let base = seed_from_text(seed_word).wrapping_add(nonce.wrapping_mul(31));
    (0..count)
        .map(|i| {
            let h = base.wrapping_add((i as u64).wrapping_mul(17));
            let calling_idx = match focus {
                CharterFocus::DeepDelvers => (i + 1) % Calling::ALL.len(),
                CharterFocus::AutomatedOutpost => (i + 2) % Calling::ALL.len(),
                CharterFocus::SettlersVanguard => i % Calling::ALL.len(),
            };
            let race = RaceId::ALL[((h >> 18) as usize) % RaceId::ALL.len()];
            let sex = if ((h >> 22) & 1) == 0 {
                Sex::Male
            } else {
                Sex::Female
            };
            let calling = Calling::ALL[calling_idx];
            let mut appearance = CharacterSpec::for_race(race, sex);
            apply_calling_attire(&mut appearance, calling);
            FounderUnit {
                name: NAMES[(h as usize) % NAMES.len()].to_owned(),
                calling,
                is_hero: i == 0,
                mining: 4 + ((h >> 3) % 6) as u8,
                craft: 4 + ((h >> 6) % 6) as u8,
                logistics: 4 + ((h >> 9) % 6) as u8,
                foraging: 4 + ((h >> 12) % 6) as u8,
                trait_name: TRAITS[((h >> 15) as usize) % TRAITS.len()],
                health_pct: 100,
                stamina_pct: 96 - (i as u8 * 3),
                mood_pct: 88,
                appearance,
            }
        })
        .collect()
}

pub use super::apply_calling_attire;

#[must_use]
pub fn build_embark_message(
    charter: &SessionCharter,
    seed: u64,
    config: WorldConfig,
) -> noumena_server::ClientMessage {
    use noumena_mod_sdk::{Coord, schema::PawnCommand};
    use noumena_server::ClientMessage;
    if charter.roster.is_empty() {
        return ClientMessage::NewWorld { seed, config };
    }
    let site = charter
        .embark_site
        .map_or(IVec3::new(32, 32, config.surface_level as i32), |s| s.pos);
    let founders = charter
        .roster
        .iter()
        .enumerate()
        .map(|(i, u)| {
            let pos = Coord {
                x: site.x + (i as i32 % 3),
                y: site.y + (i as i32 / 3),
                z: site.z,
            };
            let appearance_blob = serde_json::to_vec(&u.appearance).unwrap_or_default();
            PawnCommand::EmbarkFounder {
                pos,
                calling: u.calling as u8,
                is_hero: u.is_hero,
                skills: [u.mining, u.craft, u.logistics, u.foraging, 4],
                name: u.name.clone(),
                appearance_blob,
            }
            .encode()
        })
        .collect();
    ClientMessage::Embark {
        seed,
        config,
        site,
        avatar_mode: charter.control_mode == ControlMode::Avatar,
        founders,
    }
}
