//! Remappable persisted keybindings with conflict detection and ergonomic presets.

use bevy::prelude::KeyCode;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyPreset {
    #[default]
    Wasd,
    Esdf,
    Arrows,
}

impl KeyPreset {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Wasd => "WASD",
            Self::Esdf => "ESDF",
            Self::Arrows => "Arrows",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Wasd => Self::Esdf,
            Self::Esdf => Self::Arrows,
            Self::Arrows => Self::Wasd,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBindings {
    pub preset: KeyPreset,
    pub pan_up: String,
    pub pan_down: String,
    pub pan_left: String,
    pub pan_right: String,
    pub level_up: String,
    pub level_down: String,
    pub pause: String,
    pub toggle_mode: String,
    pub focus_colony: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self::for_preset(KeyPreset::Wasd)
    }
}

impl KeyBindings {
    #[must_use]
    pub fn for_preset(preset: KeyPreset) -> Self {
        let (u, d, l, r) = match preset {
            KeyPreset::Wasd => ("W", "S", "A", "D"),
            KeyPreset::Esdf => ("E", "D", "S", "F"),
            KeyPreset::Arrows => ("ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"),
        };
        Self {
            preset,
            pan_up: u.into(),
            pan_down: d.into(),
            pan_left: l.into(),
            pan_right: r.into(),
            level_up: "PageUp".into(),
            level_down: "PageDown".into(),
            pause: "Space".into(),
            toggle_mode: "Tab".into(),
            focus_colony: "Home".into(),
        }
    }

    /// Returns `true` if two distinct actions are bound to the same key name.
    #[must_use]
    pub fn has_conflicts(&self) -> bool {
        let all = [
            &self.pan_up,
            &self.pan_down,
            &self.pan_left,
            &self.pan_right,
            &self.level_up,
            &self.level_down,
            &self.pause,
            &self.toggle_mode,
            &self.focus_colony,
        ];
        let set: HashSet<&str> = all.iter().map(|s| s.as_str()).collect();
        set.len() != all.len()
    }

    #[must_use]
    pub fn key_code(name: &str) -> Option<KeyCode> {
        Some(match name {
            "W" => KeyCode::KeyW,
            "A" => KeyCode::KeyA,
            "S" => KeyCode::KeyS,
            "D" => KeyCode::KeyD,
            "E" => KeyCode::KeyE,
            "F" => KeyCode::KeyF,
            "Q" => KeyCode::KeyQ,
            "R" => KeyCode::KeyR,
            "ArrowUp" => KeyCode::ArrowUp,
            "ArrowDown" => KeyCode::ArrowDown,
            "ArrowLeft" => KeyCode::ArrowLeft,
            "ArrowRight" => KeyCode::ArrowRight,
            "PageUp" => KeyCode::PageUp,
            "PageDown" => KeyCode::PageDown,
            "Space" => KeyCode::Space,
            "Tab" => KeyCode::Tab,
            "Home" => KeyCode::Home,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keybinding_presets_resolve_cleanly_without_conflicts() {
        for preset in [KeyPreset::Wasd, KeyPreset::Esdf, KeyPreset::Arrows] {
            let kb = KeyBindings::for_preset(preset);
            assert!(!kb.has_conflicts(), "{preset:?} must be conflict-free");
            assert!(KeyBindings::key_code(&kb.pan_up).is_some());
            assert!(KeyBindings::key_code(&kb.pause).is_some());
        }
        let mut bad = KeyBindings::default();
        bad.pan_down = bad.pan_up.clone();
        assert!(bad.has_conflicts());
    }
}
