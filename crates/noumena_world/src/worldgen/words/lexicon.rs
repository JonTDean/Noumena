//! Original Noumena word lexicon mapping evocative words to deterministic world-generation traits.

use crate::worldgen::Biome;

/// Semantic category of a gate word, displayed in the Gate & Atlas UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordCategory {
    Climate,
    Terrain,
    Moisture,
    Resource,
    Danger,
    Arcane,
}

/// Additive trait shifts applied by one discovered word during world generation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WordEntry {
    pub word: &'static str,
    pub category: WordCategory,
    pub temp_delta: i8,
    pub moisture_delta: i16,
    pub elevation_delta: f64,
    pub mountain_delta: f64,
    pub ore_delta: f64,
    pub danger_delta: i8,
    pub biome_bias: Option<Biome>,
}

#[allow(clippy::too_many_arguments)]
const fn e(
    word: &'static str,
    category: WordCategory,
    temp_delta: i8,
    moisture_delta: i16,
    elevation_delta: f64,
    mountain_delta: f64,
    ore_delta: f64,
    danger_delta: i8,
    biome_bias: Option<Biome>,
) -> WordEntry {
    WordEntry {
        word,
        category,
        temp_delta,
        moisture_delta,
        elevation_delta,
        mountain_delta,
        ore_delta,
        danger_delta,
        biome_bias,
    }
}

use Biome::{Beach, Desert, Forest, Grassland, Mountain, Tundra};
use WordCategory::{Arcane, Climate, Danger, Moisture, Resource, Terrain};

/// Noumena's 32-word base lexicon. Unknown player words are still accepted via deterministic hash
/// perturbation, while documented words guarantee predictable trait shifts.
pub const LEXICON: [WordEntry; 32] = [
    e("ember", Climate, 16, -45, 1.0, 0.2, 0.15, 2, Some(Desert)),
    e("frost", Climate, -18, 10, 1.5, 0.15, 0.05, 2, Some(Tundra)),
    e(
        "hearth",
        Climate,
        5,
        15,
        0.0,
        -0.1,
        0.0,
        -1,
        Some(Grassland),
    ),
    e("cinder", Climate, 14, -55, 2.0, 0.35, 0.25, 3, Some(Desert)),
    e("rime", Climate, -15, -10, 0.5, 0.1, 0.1, 2, Some(Tundra)),
    e(
        "solstice",
        Climate,
        10,
        -20,
        0.0,
        0.0,
        0.0,
        0,
        Some(Grassland),
    ),
    e("spire", Terrain, -6, -10, 6.0, 0.85, 0.3, 2, Some(Mountain)),
    e("hollow", Terrain, 0, 20, -3.5, -0.25, 0.2, 1, None),
    e(
        "basin",
        Terrain,
        2,
        35,
        -4.0,
        -0.35,
        0.05,
        0,
        Some(Grassland),
    ),
    e("ridge", Terrain, -4, -5, 4.5, 0.65, 0.25, 1, Some(Mountain)),
    e(
        "archipelago",
        Terrain,
        4,
        40,
        -5.5,
        -0.15,
        0.0,
        1,
        Some(Beach),
    ),
    e("plateau", Terrain, -2, -15, 4.0, 0.2, 0.15, 1, None),
    e(
        "verdant",
        Moisture,
        2,
        65,
        0.0,
        -0.1,
        -0.05,
        -1,
        Some(Forest),
    ),
    e("mire", Moisture, 3, 75, -2.5, -0.3, -0.1, 2, Some(Forest)),
    e("oasis", Moisture, 11, 15, -1.0, -0.2, 0.0, 0, Some(Desert)),
    e("salt", Moisture, 8, -60, -1.5, -0.2, 0.1, 1, Some(Desert)),
    e("mist", Moisture, -2, 55, 0.5, 0.1, 0.0, 1, Some(Forest)),
    e("monsoon", Moisture, 6, 80, -1.0, 0.0, 0.0, 2, Some(Forest)),
    e("iron", Resource, -1, -5, 2.0, 0.25, 0.55, 1, None),
    e("copper", Resource, 1, 0, 1.5, 0.15, 0.45, 0, None),
    e(
        "quartz",
        Resource,
        -2,
        -10,
        2.5,
        0.35,
        0.4,
        0,
        Some(Mountain),
    ),
    e(
        "timber",
        Resource,
        0,
        50,
        0.5,
        -0.1,
        -0.05,
        -1,
        Some(Forest),
    ),
    e("lichen", Resource, -8, 25, 1.0, 0.1, 0.1, 0, Some(Tundra)),
    e("coal", Resource, 2, -15, 1.0, 0.15, 0.5, 1, None),
    e("abyss", Danger, -7, 20, -2.0, 0.4, 0.35, 4, None),
    e("ash", Danger, 12, -50, 2.0, 0.3, 0.25, 3, Some(Desert)),
    e("gale", Danger, -5, 25, 3.0, 0.45, 0.05, 3, Some(Mountain)),
    e(
        "quiet",
        Danger,
        0,
        15,
        0.0,
        -0.2,
        -0.05,
        -3,
        Some(Grassland),
    ),
    e("echo", Arcane, -3, 10, 1.5, 0.3, 0.2, 2, None),
    e(
        "lantern",
        Arcane,
        4,
        10,
        0.5,
        0.0,
        0.15,
        -2,
        Some(Grassland),
    ),
    e("threshold", Arcane, 0, 5, 1.0, 0.2, 0.3, 1, None),
    e("aether", Arcane, -4, 30, 3.0, 0.4, 0.35, 2, Some(Mountain)),
];

/// Look up a normalized lowercase word in the base lexicon.
#[must_use]
pub fn lookup_word(word: &str) -> Option<&'static WordEntry> {
    LEXICON.iter().find(|entry| entry.word == word)
}
