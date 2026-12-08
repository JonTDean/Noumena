//! Deterministic 1–10 word world generation: derives both a canonical seed and measurable trait
//! biases (climate, moisture, elevation, mountains, ore richness, danger, and biome preference).

mod lexicon;

pub use lexicon::{LEXICON, WordCategory, WordEntry, lookup_word};

use crate::worldgen::Biome;
use std::fmt;
use xxhash_rust::xxh3::xxh3_64;

/// Minimum and maximum number of words accepted by the Gate dialer.
pub const MIN_WORLD_WORDS: usize = 1;
pub const MAX_WORLD_WORDS: usize = 10;

/// Aggregate trait shifts derived from 1–10 words. [`WorldTraits::default`] is an exact no-op so
/// legacy numeric seeds remain bit-for-bit identical.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldTraits {
    pub temp_offset: i8,
    pub moisture_offset: i16,
    pub elevation_bias: f64,
    pub mountain_scale: f64,
    pub ore_abundance: f64,
    pub danger_level: u8,
    pub biome_bias: Option<Biome>,
}

impl Default for WorldTraits {
    fn default() -> Self {
        Self {
            temp_offset: 0,
            moisture_offset: 0,
            elevation_bias: 0.0,
            mountain_scale: 1.0,
            ore_abundance: 1.0,
            danger_level: 3,
            biome_bias: None,
        }
    }
}

/// Complete deterministic specification derived from a list of 1–10 words.
#[derive(Clone, Debug, PartialEq)]
pub struct WordWorldSpec {
    pub words: Vec<String>,
    pub seed: u64,
    pub traits: WorldTraits,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WordError {
    Empty,
    TooMany(usize),
    BlankWord,
}

impl fmt::Display for WordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "at least {MIN_WORLD_WORDS} word is required"),
            Self::TooMany(n) => write!(f, "at most {MAX_WORLD_WORDS} words allowed (got {n})"),
            Self::BlankWord => f.write_str("words cannot be blank"),
        }
    }
}

impl std::error::Error for WordError {}

/// Derives a deterministic seed and clamped [`WorldTraits`] from 1–10 words.
/// Same normalized words in the same order always yield identical output.
pub fn world_from_words<S: AsRef<str>>(raw_words: &[S]) -> Result<WordWorldSpec, WordError> {
    if raw_words.is_empty() {
        return Err(WordError::Empty);
    }
    if raw_words.len() > MAX_WORLD_WORDS {
        return Err(WordError::TooMany(raw_words.len()));
    }
    let mut words = Vec::with_capacity(raw_words.len());
    let mut seed_buf = Vec::from(*b"NOUMENA-WORDS-V1");
    let mut temp = 0i32;
    let mut moist = 0i32;
    let mut elev = 0.0f64;
    let mut mtn = 1.0f64;
    let mut ore = 1.0f64;
    let mut danger = 3i32;
    let mut biome_bias = None;

    for raw in raw_words {
        let normalized = raw.as_ref().trim().to_ascii_lowercase();
        if normalized.is_empty() {
            return Err(WordError::BlankWord);
        }
        seed_buf.extend_from_slice(&(normalized.len() as u32).to_le_bytes());
        seed_buf.extend_from_slice(normalized.as_bytes());
        if let Some(entry) = lookup_word(&normalized) {
            temp += i32::from(entry.temp_delta);
            moist += i32::from(entry.moisture_delta);
            elev += entry.elevation_delta;
            mtn += entry.mountain_delta;
            ore += entry.ore_delta;
            danger += i32::from(entry.danger_delta);
            if biome_bias.is_none() && entry.biome_bias.is_some() {
                biome_bias = entry.biome_bias;
            }
        } else {
            let h = xxh3_64(normalized.as_bytes());
            temp += ((h & 0x0F) as i32) - 8;
            moist += (((h >> 8) & 0x3F) as i32) - 32;
            elev += ((((h >> 16) & 0x0F) as f64) - 8.0) * 0.25;
            ore += ((((h >> 24) & 0x0F) as f64) - 8.0) * 0.02;
            danger += (((h >> 32) & 0x03) as i32) - 1;
        }
        words.push(normalized);
    }

    let seed = xxh3_64(&seed_buf);
    let traits = WorldTraits {
        temp_offset: temp.clamp(-35, 35) as i8,
        moisture_offset: moist.clamp(-140, 140) as i16,
        elevation_bias: elev.clamp(-8.0, 10.0),
        mountain_scale: mtn.clamp(0.4, 2.4),
        ore_abundance: ore.clamp(0.4, 2.5),
        danger_level: danger.clamp(0, 10) as u8,
        biome_bias,
    };
    Ok(WordWorldSpec {
        words,
        seed,
        traits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_words_are_deterministic_and_case_insensitive() {
        let a = world_from_words(&["Ember", "Spire", "Iron"]).expect("valid");
        let b = world_from_words(&["ember", " spire ", "IRON"]).expect("valid");
        assert_eq!(a, b);
    }

    #[test]
    fn changing_a_word_shifts_documented_traits() {
        let cold = world_from_words(&["frost", "mire"]).expect("valid");
        let hot = world_from_words(&["ember", "salt"]).expect("valid");
        assert!(hot.traits.temp_offset > cold.traits.temp_offset);
        assert!(cold.traits.moisture_offset > hot.traits.moisture_offset);
        assert_ne!(cold.seed, hot.seed);

        let flat = world_from_words(&["basin"]).expect("valid");
        let tall = world_from_words(&["spire", "iron"]).expect("valid");
        assert!(tall.traits.elevation_bias > flat.traits.elevation_bias);
        assert!(tall.traits.ore_abundance > flat.traits.ore_abundance);
    }

    #[test]
    fn rejects_empty_blank_and_more_than_ten_words() {
        assert_eq!(world_from_words::<&str>(&[]), Err(WordError::Empty));
        assert_eq!(
            world_from_words(&["ember", "   "]),
            Err(WordError::BlankWord)
        );
        let eleven = ["ember"; 11];
        assert_eq!(world_from_words(&eleven), Err(WordError::TooMany(11)));
    }
}
