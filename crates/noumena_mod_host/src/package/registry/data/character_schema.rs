//! Moddable procedural character rig and layered sprite-sheet appearance schemas (Mod API 0.2).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Validated procedural character rig definition loaded from an appearance TOML (`[character]`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProceduralAppearance {
    pub race: String,
    #[serde(default = "default_sex")]
    pub sex: String,
    pub height: Option<f32>,
    pub width: Option<f32>,
    pub pattern: Option<u8>,
    pub seed: Option<u8>,
    pub colors: Option<[String; 7]>,
    #[serde(default)]
    pub variants: BTreeMap<String, String>,
    #[serde(default)]
    pub outfit: BTreeMap<String, String>,
    #[serde(default)]
    pub parts: BTreeMap<String, bool>,
}

/// One sprite-sheet texture layer (`[[layer]]`) in a moddable layered-sprite appearance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpriteLayer {
    pub id: String,
    pub texture: String,
    #[serde(default = "default_cell_size")]
    pub cell_size: u16,
    #[serde(default = "default_pivot")]
    pub pivot: [u16; 2],
    #[serde(default = "default_tint")]
    pub tint: [u8; 4],
}

/// Directional animation clip (`[animations.<state>]`) for a layered sprite sheet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpriteAnimation {
    pub duration_ms: u32,
    #[serde(default = "default_loop")]
    pub r#loop: bool,
    pub directions: BTreeMap<String, Vec<[u16; 4]>>,
}

const VALID_RACES: [&str; 18] = [
    "human",
    "elf",
    "dwarf",
    "lizardfolk",
    "orc",
    "half-orc",
    "halfling",
    "gnome",
    "giant",
    "angel",
    "demon",
    "dragonfolk",
    "merfolk",
    "beastfolk-dog",
    "beastfolk-cat",
    "elemental-earth",
    "elemental-fire",
    "elemental-water",
];

const VALID_DIRECTIONS: [&str; 4] = ["south", "east", "north", "west"];

fn default_sex() -> String {
    "male".into()
}

const fn default_cell_size() -> u16 {
    128
}

const fn default_pivot() -> [u16; 2] {
    [64, 112]
}

const fn default_tint() -> [u8; 4] {
    [255, 255, 255, 255]
}

const fn default_loop() -> bool {
    true
}

impl ProceduralAppearance {
    pub(super) fn valid(&self) -> bool {
        if !VALID_RACES.contains(&self.race.as_str()) {
            return false;
        }
        if !matches!(self.sex.as_str(), "male" | "female") {
            return false;
        }
        if let Some(h) = self.height
            && !(0.5..=1.25).contains(&h)
        {
            return false;
        }
        if let Some(w) = self.width
            && !(0.65..=1.3).contains(&w)
        {
            return false;
        }
        if let Some(p) = self.pattern
            && p > 5
        {
            return false;
        }
        if let Some(colors) = &self.colors
            && !colors.iter().all(|hex| valid_hex(hex))
        {
            return false;
        }
        self.variants.len() <= 64 && self.outfit.len() <= 32 && self.parts.len() <= 64
    }
}

impl SpriteLayer {
    pub(super) fn valid(&self) -> bool {
        !self.id.is_empty()
            && !self.texture.is_empty()
            && (16..=512).contains(&self.cell_size)
            && self.pivot[0] <= self.cell_size
            && self.pivot[1] <= self.cell_size
    }
}

impl SpriteAnimation {
    pub(super) fn valid(&self) -> bool {
        self.duration_ms > 0
            && !self.directions.is_empty()
            && self.directions.iter().all(|(dir, frames)| {
                VALID_DIRECTIONS.contains(&dir.as_str())
                    && !frames.is_empty()
                    && frames.len() <= 32
                    && frames.iter().all(|&[_, _, w, h]| w > 0 && h > 0)
            })
    }
}

fn valid_hex(s: &str) -> bool {
    let Some(hex) = s.strip_prefix('#') else {
        return false;
    };
    hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}
