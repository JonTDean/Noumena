//! Persistent client preferences for themes, typography, camera, simulation, and debug mode.

pub mod a11y;
mod apply;
pub mod i18n;
pub(crate) mod ledger;
pub mod theme;

use std::fs;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

pub use a11y::{ColorVisionMode, KeyBindings, KeyPreset, apply_vision_palette};
pub use apply::{FontRole, ThemeBg, ThemeBorder, ThemeText};
pub(crate) use apply::{apply_settings, init_fonts, sync_button_fills};
pub use i18n::LocaleId;
pub use theme::{FontPairingId, PaletteRgba, ThemeId, UiFonts, catalog};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HudDensity {
    #[default]
    Full,
    Compact,
    Minimal,
}

impl HudDensity {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Compact => "Compact",
            Self::Minimal => "Minimal",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Full => Self::Compact,
            Self::Compact => Self::Minimal,
            Self::Minimal => Self::Full,
        }
    }
}

#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClientSettings {
    pub theme: ThemeId,
    pub font_pairing: FontPairingId,
    pub ui_scale: f32,
    pub hud_density: HudDensity,
    pub show_cursor_inspector: bool,
    pub show_controls_hint: bool,
    pub pause_on_menu: bool,
    pub pan_speed: f32,
    pub zoom_sensitivity: f32,
    pub invert_zoom: bool,
    pub vsync: bool,
    pub fullscreen: bool,
    pub debug_enabled: bool,
    pub locale: LocaleId,
    pub color_vision: ColorVisionMode,
    pub key_bindings: KeyBindings,
}

impl Default for ClientSettings {
    fn default() -> Self {
        Self {
            theme: ThemeId::HearthstoneMoss,
            font_pairing: FontPairingId::CarvedSanctuary,
            ui_scale: 1.0,
            hud_density: HudDensity::Full,
            show_cursor_inspector: true,
            show_controls_hint: true,
            pause_on_menu: false,
            pan_speed: 32.0,
            zoom_sensitivity: 1.0,
            invert_zoom: false,
            vsync: true,
            fullscreen: false,
            debug_enabled: false,
            locale: LocaleId::EnUs,
            color_vision: ColorVisionMode::Standard,
            key_bindings: KeyBindings::default(),
        }
    }
}

impl ClientSettings {
    #[must_use]
    pub fn palette(&self) -> PaletteRgba {
        apply_vision_palette(catalog().theme(self.theme).colors, self.color_vision)
    }

    pub fn clamp_ranges(&mut self) {
        self.ui_scale = self.ui_scale.clamp(0.85, 1.50);
        self.pan_speed = self.pan_speed.clamp(16.0, 96.0);
        self.zoom_sensitivity = self.zoom_sensitivity.clamp(0.5, 2.0);
    }

    #[must_use]
    pub fn load_from_path(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut settings: Self = serde_json::from_str(&raw).unwrap_or_default();
        settings.clamp_ranges();
        settings
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Could not create config directory: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Could not serialize settings: {e}"))?;
        fs::write(path, json).map_err(|e| format!("Could not write settings: {e}"))
    }

    #[must_use]
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("org", "Noumena", "noumena")
            .map(|dirs| dirs.config_dir().join("settings.json"))
    }

    #[must_use]
    pub fn load_persisted() -> Self {
        Self::config_path().map_or_else(Self::default, |path| Self::load_from_path(&path))
    }

    pub fn persist(&self) {
        if let Some(path) = Self::config_path() {
            let _ = self.save_to_path(&path);
        }
    }
}
