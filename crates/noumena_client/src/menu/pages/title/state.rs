//! Start Screen phase, New World draft presets, and TitleState resource.

use bevy::prelude::*;
use noumena_sim::SimSpeed;
use noumena_world::WorldConfig;

use super::diorama::VistaInfo;
use crate::menu::MenuState;
use crate::menu::actions::saves_dir;
use crate::menu::pages::world::{SaveSummary, list_saves_detailed};

pub(super) const WORLD_WORDS: [&str; 8] = [
    "verdanthallow",
    "cindervale",
    "mossgate",
    "amberhollow",
    "starwell",
    "oakenspire",
    "frostmarch",
    "hearthstone",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppPhase {
    Title,
    #[default]
    InGame,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleView {
    #[default]
    Home,
    NewWorld,
    Load,
    Entering,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorldScale {
    Pocket,
    Valley,
    #[default]
    Continent,
}

impl WorldScale {
    #[must_use]
    pub const fn tiles(self) -> u32 {
        match self {
            Self::Pocket => 512,
            Self::Valley => 2048,
            Self::Continent => 4096,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorldDepth {
    Shallow,
    #[default]
    Standard,
    Deep,
}

impl WorldDepth {
    #[must_use]
    pub const fn levels(self) -> u32 {
        match self {
            Self::Shallow => 32,
            Self::Standard => 64,
            Self::Deep => 96,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewWorldDraft {
    pub word: String,
    pub word_index: usize,
    pub scale: WorldScale,
    pub depth: WorldDepth,
    pub start_speed: SimSpeed,
}

impl Default for NewWorldDraft {
    fn default() -> Self {
        Self {
            word: WORLD_WORDS[0].to_owned(),
            word_index: 0,
            scale: WorldScale::Continent,
            depth: WorldDepth::Standard,
            start_speed: SimSpeed::X1,
        }
    }
}

impl NewWorldDraft {
    #[must_use]
    pub fn world_config(&self) -> WorldConfig {
        let dim = self.scale.tiles();
        let levels = self.depth.levels();
        let surface = levels * 5 / 8;
        WorldConfig {
            width: dim,
            depth: dim,
            levels,
            surface_level: surface,
            sea_level: surface,
        }
    }
}

#[derive(Resource, Clone, Debug)]
pub struct TitleState {
    pub phase: AppPhase,
    pub view: TitleView,
    pub draft: NewWorldDraft,
    pub latest_save: Option<SaveSummary>,
    pub confirm_delete: bool,
    pub active_vista: Option<VistaInfo>,
    pub vista_nonce: u64,
    pub vista_dirty: bool,
    pub pending_speed: Option<SimSpeed>,
}

impl TitleState {
    #[must_use]
    pub fn for_phase(phase: AppPhase) -> Self {
        Self {
            phase,
            view: TitleView::Home,
            draft: NewWorldDraft::default(),
            latest_save: None,
            confirm_delete: false,
            active_vista: None,
            vista_nonce: 1,
            vista_dirty: phase == AppPhase::Title,
            pending_speed: None,
        }
    }

    #[must_use]
    pub const fn is_title(&self) -> bool {
        matches!(self.phase, AppPhase::Title)
    }

    pub fn refresh_saves(&mut self, menu: &mut MenuState) {
        if let Ok(dir) = saves_dir()
            && let Ok(list) = list_saves_detailed(&dir)
        {
            self.latest_save = list.first().cloned();
            menu.files = list.into_iter().map(|s| s.path).collect();
            menu.selected = menu.selected.min(menu.files.len().saturating_sub(1));
        }
    }
}

impl Default for TitleState {
    fn default() -> Self {
        Self::for_phase(AppPhase::InGame)
    }
}
