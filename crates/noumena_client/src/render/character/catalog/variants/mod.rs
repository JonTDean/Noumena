//! All 168 head/face/hair variants and 528 body/wardrobe/feature choices.

pub mod features;
pub mod head;
pub mod wardrobe;

pub use features::{BODY_PROFILES, FEATURE_CATALOG, FEATURE_PARTS, FOOT_PROFILES, HAND_PROFILES};
pub use head::HEAD_CATALOG;
pub use wardrobe::{
    ADORNMENTS, ARM_OUTFITS, BACK_OUTFITS, FOOT_OUTFITS, HAND_OUTFITS, LEG_OUTFITS,
    SHOULDER_OUTFITS, TORSO_OUTFITS, WAIST_OUTFITS,
};

#[must_use]
pub fn head_variants(part: &str) -> Option<&'static [&'static str; 12]> {
    HEAD_CATALOG
        .iter()
        .find(|(k, _)| *k == part)
        .map(|(_, v)| v)
}

#[must_use]
pub fn body_variants(part: &str) -> &'static [&'static str; 12] {
    if let Some((_, list)) = FEATURE_CATALOG.iter().find(|(k, _)| *k == part) {
        return list;
    }
    if part.ends_with("_hand") {
        &HAND_PROFILES
    } else if part.ends_with("_foot") {
        &FOOT_PROFILES
    } else {
        &BODY_PROFILES
    }
}

#[must_use]
pub fn outfit_list(part: &str) -> &'static [&'static str; 12] {
    if FEATURE_PARTS.contains(&part) {
        return &ADORNMENTS;
    }
    match part {
        "chest" => &TORSO_OUTFITS,
        "waist" => &WAIST_OUTFITS,
        "upper_back" | "lower_back" => &BACK_OUTFITS,
        p if p.ends_with("_shoulder") => &SHOULDER_OUTFITS,
        p if p.ends_with("_arm") => &ARM_OUTFITS,
        p if p.ends_with("_leg") => &LEG_OUTFITS,
        p if p.ends_with("_hand") => &HAND_OUTFITS,
        p if p.ends_with("_foot") => &FOOT_OUTFITS,
        _ => &TORSO_OUTFITS,
    }
}

#[must_use]
pub fn default_outfit(part: &str) -> &'static str {
    if matches!(part, "chest" | "waist" | "upper_back" | "lower_back")
        || part.ends_with("_shoulder")
        || part.ends_with("_arm")
        || part.ends_with("_leg")
        || part.ends_with("_foot")
    {
        outfit_list(part)[0]
    } else {
        "none"
    }
}

#[must_use]
pub fn outfit_index(part: &str, name: &str) -> Option<usize> {
    if name == "none" {
        return None;
    }
    outfit_list(part).iter().position(|&id| id == name)
}

#[must_use]
pub fn variant_index(part: &str, name: &str) -> Option<usize> {
    if let Some(list) = head_variants(part) {
        return list.iter().position(|&id| id == name);
    }
    body_variants(part).iter().position(|&id| id == name)
}
