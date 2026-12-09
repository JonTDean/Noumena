//! Okabe-Ito-inspired colour-blind-safe and high-contrast semantic palette overrides.

use crate::menu::settings::theme::PaletteRgba;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColorVisionMode {
    #[default]
    Standard,
    Deuteranopia,
    Protanopia,
    Tritanopia,
    HighContrast,
}

impl ColorVisionMode {
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Deuteranopia,
        Self::Protanopia,
        Self::Tritanopia,
        Self::HighContrast,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Deuteranopia => "Deuteranopia",
            Self::Protanopia => "Protanopia",
            Self::Tritanopia => "Tritanopia",
            Self::HighContrast => "High Contrast",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Standard => Self::Deuteranopia,
            Self::Deuteranopia => Self::Protanopia,
            Self::Protanopia => Self::Tritanopia,
            Self::Tritanopia => Self::HighContrast,
            Self::HighContrast => Self::Standard,
        }
    }
}

/// Remaps semantic accent/positive/danger/border tokens for colour-vision safety.
#[must_use]
pub const fn apply_vision_palette(mut p: PaletteRgba, mode: ColorVisionMode) -> PaletteRgba {
    match mode {
        ColorVisionMode::Standard => p,
        ColorVisionMode::Deuteranopia | ColorVisionMode::Protanopia => {
            // Okabe-Ito sky blue / vermilion / amber — high contrast without red-green confusion.
            p.accent = [0.34, 0.71, 0.91, 1.0];
            p.accent_hover = [0.46, 0.79, 0.96, 1.0];
            p.positive = [0.0, 0.62, 0.45, 1.0];
            p.danger = [0.84, 0.37, 0.0, 1.0];
            p
        }
        ColorVisionMode::Tritanopia => {
            // Blue-yellow safe: vermilion / teal / rose.
            p.accent = [0.84, 0.37, 0.0, 1.0];
            p.accent_hover = [0.92, 0.48, 0.14, 1.0];
            p.positive = [0.0, 0.62, 0.45, 1.0];
            p.danger = [0.80, 0.47, 0.65, 1.0];
            p
        }
        ColorVisionMode::HighContrast => {
            p.ink_primary = [1.0, 1.0, 1.0, 1.0];
            p.ink_muted = [0.86, 0.88, 0.90, 1.0];
            p.accent = [1.0, 0.84, 0.18, 1.0];
            p.accent_hover = [1.0, 0.92, 0.45, 1.0];
            p.ink_on_accent = [0.04, 0.04, 0.04, 1.0];
            p.positive = [0.35, 0.96, 0.62, 1.0];
            p.danger = [1.0, 0.36, 0.36, 1.0];
            p.border_strong = [0.92, 0.94, 0.96, 1.0];
            p
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::settings::{ThemeId, catalog};

    #[test]
    fn color_vision_modes_transform_semantic_tokens_distinctly() {
        let base = catalog().theme(ThemeId::HearthstoneMoss).colors;
        let deut = apply_vision_palette(base, ColorVisionMode::Deuteranopia);
        let trit = apply_vision_palette(base, ColorVisionMode::Tritanopia);
        let hc = apply_vision_palette(base, ColorVisionMode::HighContrast);
        assert_ne!(deut.positive, deut.danger);
        assert_ne!(trit.positive, trit.danger);
        assert_eq!(hc.ink_primary, [1.0, 1.0, 1.0, 1.0]);
    }
}
