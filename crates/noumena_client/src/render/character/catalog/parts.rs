//! Stable anatomy and wardrobe part IDs (`1..=60`) and per-part visibility resolution.

use super::{CharacterSpec, LayerMode, variants};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartGroup {
    Body,
    Head,
    Hair,
    Features,
    Action,
    Clothing,
}

#[derive(Clone, Copy, Debug)]
pub struct RenderOptions {
    pub resolution: u32,
    pub layer: LayerMode,
    pub traits: bool,
    pub clothes: bool,
    pub hair: bool,
    pub props: bool,
    pub highlight_part: u8,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            resolution: 128,
            layer: LayerMode::All,
            traits: true,
            clothes: true,
            hair: true,
            props: true,
            highlight_part: 0,
        }
    }
}

pub const PART_IDS: [(&str, u8, PartGroup); 60] = [
    ("neck", 1, PartGroup::Body),
    ("chest", 2, PartGroup::Body),
    ("waist", 3, PartGroup::Body),
    ("left_shoulder", 4, PartGroup::Body),
    ("right_shoulder", 5, PartGroup::Body),
    ("left_arm", 6, PartGroup::Body),
    ("right_arm", 7, PartGroup::Body),
    ("left_leg", 8, PartGroup::Body),
    ("right_leg", 9, PartGroup::Body),
    ("left_hand", 10, PartGroup::Body),
    ("right_hand", 11, PartGroup::Body),
    ("left_foot", 12, PartGroup::Body),
    ("right_foot", 13, PartGroup::Body),
    ("lower_back", 14, PartGroup::Body),
    ("upper_back", 15, PartGroup::Body),
    ("head", 16, PartGroup::Head),
    ("eyes", 17, PartGroup::Head),
    ("nose", 18, PartGroup::Head),
    ("mouth", 19, PartGroup::Head),
    ("ears", 20, PartGroup::Head),
    ("forehead", 21, PartGroup::Head),
    ("teeth", 22, PartGroup::Head),
    ("hair_front", 23, PartGroup::Hair),
    ("hair_back", 24, PartGroup::Hair),
    ("hair_side", 25, PartGroup::Hair),
    ("hair_top", 26, PartGroup::Hair),
    ("beard", 27, PartGroup::Hair),
    ("moustache", 28, PartGroup::Hair),
    ("eyebrows", 29, PartGroup::Hair),
    ("wings", 30, PartGroup::Features),
    ("tail", 31, PartGroup::Features),
    ("crest", 32, PartGroup::Features),
    ("horns", 33, PartGroup::Features),
    ("halo", 34, PartGroup::Features),
    ("held_item", 35, PartGroup::Action),
    ("action_effect", 36, PartGroup::Action),
    ("fins", 37, PartGroup::Features),
    ("elemental_mantle", 38, PartGroup::Features),
    ("wear_neck", 39, PartGroup::Clothing),
    ("wear_chest", 40, PartGroup::Clothing),
    ("wear_waist", 41, PartGroup::Clothing),
    ("wear_left_shoulder", 42, PartGroup::Clothing),
    ("wear_right_shoulder", 43, PartGroup::Clothing),
    ("wear_left_arm", 44, PartGroup::Clothing),
    ("wear_right_arm", 45, PartGroup::Clothing),
    ("wear_left_leg", 46, PartGroup::Clothing),
    ("wear_right_leg", 47, PartGroup::Clothing),
    ("wear_left_hand", 48, PartGroup::Clothing),
    ("wear_right_hand", 49, PartGroup::Clothing),
    ("wear_left_foot", 50, PartGroup::Clothing),
    ("wear_right_foot", 51, PartGroup::Clothing),
    ("wear_lower_back", 52, PartGroup::Clothing),
    ("wear_upper_back", 53, PartGroup::Clothing),
    ("wear_wings", 54, PartGroup::Clothing),
    ("wear_tail", 55, PartGroup::Clothing),
    ("wear_crest", 56, PartGroup::Clothing),
    ("wear_horns", 57, PartGroup::Clothing),
    ("wear_halo", 58, PartGroup::Clothing),
    ("wear_fins", 59, PartGroup::Clothing),
    ("wear_elemental_mantle", 60, PartGroup::Clothing),
];

#[must_use]
pub fn part_meta(key: &str) -> Option<(u8, PartGroup)> {
    PART_IDS
        .iter()
        .find(|(k, _, _)| *k == key)
        .map(|&(_, id, g)| (id, g))
}

#[must_use]
pub fn part_id(key: &str) -> u8 {
    part_meta(key).map_or(2, |(id, _)| id)
}

#[must_use]
pub fn default_visible(spec: &CharacterSpec, key: &str) -> bool {
    if let Some(parent) = key.strip_prefix("wear_") {
        let sel = spec
            .outfit
            .get(parent)
            .map(String::as_str)
            .unwrap_or_else(|| variants::default_outfit(parent));
        return sel != "none";
    }
    if spec.variants.contains_key(key) {
        return true;
    }
    let preset = spec.preset();
    if matches!(key, "beard" | "moustache") {
        return preset.feature == "beard" && spec.sex == super::Sex::Male;
    }
    if key.starts_with("hair_") {
        return !matches!(
            preset.feature,
            "crest" | "horns" | "crag" | "flame" | "wave" | "fin"
        );
    }
    true
}

#[must_use]
pub fn visible(spec: &CharacterSpec, key: &str, opts: &RenderOptions) -> bool {
    let Some((_, group)) = part_meta(key) else {
        return false;
    };
    if opts.layer == LayerMode::Anatomy && group == PartGroup::Clothing {
        return false;
    }
    if opts.layer == LayerMode::Outfit && group != PartGroup::Clothing {
        return false;
    }
    if group == PartGroup::Clothing {
        let parent = &key[5..];
        if !opts.clothes || spec.parts.get(parent) == Some(&false) {
            return false;
        }
        if !opts.traits && variants::FEATURE_PARTS.contains(&parent) {
            return false;
        }
    }
    if !opts.props && group == PartGroup::Action {
        return false;
    }
    if !opts.hair && group == PartGroup::Hair {
        return false;
    }
    if !opts.traits && group == PartGroup::Features {
        return false;
    }
    spec.parts
        .get(key)
        .copied()
        .unwrap_or_else(|| default_visible(spec, key))
}
