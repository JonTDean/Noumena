//! Design tokens exported from `tools/ui-studio/` and bundled SIL OFL-1.1 fonts.

use std::collections::HashMap;
use std::sync::OnceLock;

use bevy::prelude::*;
use bevy::text::FontSource;
use serde::{Deserialize, Serialize};

const THEMES_JSON: &str = include_str!("themes.json");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    #[default]
    HearthstoneMoss,
    CartographerSlate,
    NaturalistParchment,
    SurveyorBlueprint,
}

impl ThemeId {
    pub const ALL: [Self; 4] = [
        Self::HearthstoneMoss,
        Self::CartographerSlate,
        Self::NaturalistParchment,
        Self::SurveyorBlueprint,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        &catalog().theme(self).name
    }

    #[must_use]
    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&v| v == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontPairingId {
    #[default]
    CarvedSanctuary,
    ArcaneChronicle,
    RunicWayfinder,
    AstralObservatory,
}

impl FontPairingId {
    pub const ALL: [Self; 4] = [
        Self::CarvedSanctuary,
        Self::ArcaneChronicle,
        Self::RunicWayfinder,
        Self::AstralObservatory,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        &catalog().font(self).name
    }

    #[must_use]
    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&v| v == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct ThemeCatalog {
    pub schema_version: u32,
    pub default_theme: ThemeId,
    pub default_font_pairing: FontPairingId,
    pub fonts: Vec<FontPairingTokens>,
    pub themes: Vec<ThemeTokens>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FontPairingTokens {
    pub id: FontPairingId,
    pub name: String,
    pub mood: String,
    pub display_family: String,
    pub body_family: String,
    pub mono_family: String,
    pub display_uppercase: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ThemeTokens {
    pub id: ThemeId,
    pub name: String,
    pub tagline: String,
    pub colors: PaletteRgba,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct PaletteRgba {
    pub scrim: [f32; 4],
    pub surface_hud: [f32; 4],
    pub surface_panel: [f32; 4],
    pub surface_card: [f32; 4],
    pub surface_field: [f32; 4],
    pub border: [f32; 4],
    pub border_strong: [f32; 4],
    pub ink_primary: [f32; 4],
    pub ink_muted: [f32; 4],
    pub ink_on_accent: [f32; 4],
    pub accent: [f32; 4],
    pub accent_hover: [f32; 4],
    pub accent_soft: [f32; 4],
    pub positive: [f32; 4],
    pub warning: [f32; 4],
    pub danger: [f32; 4],
    pub button: [f32; 4],
    pub button_hover: [f32; 4],
    pub button_pressed: [f32; 4],
}

impl PaletteRgba {
    #[must_use]
    pub const fn color(c: [f32; 4]) -> Color {
        Color::srgba(c[0], c[1], c[2], c[3])
    }
}

impl ThemeCatalog {
    #[must_use]
    pub fn theme(&self, id: ThemeId) -> &ThemeTokens {
        self.themes
            .iter()
            .find(|t| t.id == id)
            .unwrap_or(&self.themes[0])
    }

    #[must_use]
    pub fn font(&self, id: FontPairingId) -> &FontPairingTokens {
        self.fonts
            .iter()
            .find(|f| f.id == id)
            .unwrap_or(&self.fonts[0])
    }
}

#[must_use]
pub fn catalog() -> &'static ThemeCatalog {
    static CATALOG: OnceLock<ThemeCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(THEMES_JSON).expect("valid exported themes.json"))
}

#[derive(Clone, Default)]
pub struct FontSet {
    pub display: FontSource,
    pub body: FontSource,
    pub mono: FontSource,
}

#[derive(Resource, Default)]
pub struct UiFonts(HashMap<FontPairingId, FontSet>);

impl UiFonts {
    #[must_use]
    pub fn for_pairing(&self, id: FontPairingId) -> FontSet {
        self.0.get(&id).cloned().unwrap_or_default()
    }

    pub fn load_embedded(fonts: &mut Assets<Font>) -> Self {
        let mut add =
            |bytes: &[u8]| FontSource::Handle(fonts.add(Font::from_bytes(bytes.to_vec())));
        type FontBytes = (FontPairingId, &'static [u8], &'static [u8], &'static [u8]);
        let pairs: [FontBytes; 4] = [
            (
                FontPairingId::CarvedSanctuary,
                include_bytes!("../../../assets/fonts/Cinzel-SemiBold.ttf"),
                include_bytes!("../../../assets/fonts/AlegreyaSans-Regular.ttf"),
                include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
            ),
            (
                FontPairingId::ArcaneChronicle,
                include_bytes!("../../../assets/fonts/CormorantGaramond-SemiBold.ttf"),
                include_bytes!("../../../assets/fonts/Spectral-Regular.ttf"),
                include_bytes!("../../../assets/fonts/FiraCode-Regular.ttf"),
            ),
            (
                FontPairingId::RunicWayfinder,
                include_bytes!("../../../assets/fonts/Philosopher-Bold.ttf"),
                include_bytes!("../../../assets/fonts/Vollkorn-Regular.ttf"),
                include_bytes!("../../../assets/fonts/IBMPlexMono-Regular.ttf"),
            ),
            (
                FontPairingId::AstralObservatory,
                include_bytes!("../../../assets/fonts/Marcellus-Regular.ttf"),
                include_bytes!("../../../assets/fonts/CrimsonPro-Regular.ttf"),
                include_bytes!("../../../assets/fonts/SpaceMono-Regular.ttf"),
            ),
        ];
        let map = pairs
            .into_iter()
            .map(|(id, d, b, m)| {
                (
                    id,
                    FontSet {
                        display: add(d),
                        body: add(b),
                        mono: add(m),
                    },
                )
            })
            .collect();
        Self(map)
    }
}
