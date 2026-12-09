//! Declarative v0.5 mod UI extension schemas: panels, overlays, inspectors, and controls.

use serde::{Deserialize, Serialize};

/// Surface where a mod's UI extension mounts inside the client HUD.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UiSurface {
    Panel,
    Overlay,
    Inspector,
    Control,
}

/// Clickable action control exposed by a mod UI extension.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiControlDef {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub action_code: u16,
}

/// Validated mod UI extension declaration from `[[definitions]] kind = "ui-extension"`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiExtensionDef {
    pub surface: UiSurface,
    pub title: String,
    #[serde(default)]
    pub event_tag: Option<u16>,
    #[serde(default)]
    pub overlay_color: Option<[u8; 4]>,
    #[serde(default)]
    pub controls: Vec<UiControlDef>,
}

impl UiExtensionDef {
    pub(crate) fn validate(&self) -> Option<&'static str> {
        if self.title.trim().is_empty() || self.title.len() > 64 {
            return Some("ui extension title must be 1..=64 bytes");
        }
        if self.controls.len() > 8 {
            return Some("ui extension may declare at most 8 controls");
        }
        for c in &self.controls {
            if c.id.trim().is_empty()
                || c.id.len() > 32
                || c.label.trim().is_empty()
                || c.label.len() > 32
            {
                return Some("invalid ui extension control id or label");
            }
        }
        None
    }
}
