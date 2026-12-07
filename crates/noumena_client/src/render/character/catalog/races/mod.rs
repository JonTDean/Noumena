//! All 18 fantasy race presets ported directly from `docs/art/game/procedural/definitions.js`.

mod kinfolk;
mod mythic;

#[derive(Clone, Copy, Debug)]
pub struct RacePreset {
    pub id: &'static str,
    pub label: &'static str,
    pub height: f32,
    pub width: f32,
    pub ears: &'static str,
    pub tail: &'static str,
    pub wings: &'static str,
    pub feature: &'static str,
    pub pattern: u8,
    pub seed: u8,
    pub colors: [[u8; 3]; 7],
}

const fn rgb(hex: u32) -> [u8; 3] {
    [
        ((hex >> 16) & 255) as u8,
        ((hex >> 8) & 255) as u8,
        (hex & 255) as u8,
    ]
}

const fn pal(
    skin: u32,
    cloth: u32,
    hair: u32,
    accent: u32,
    eyes: u32,
    glow: u32,
    boots: u32,
) -> [[u8; 3]; 7] {
    [
        rgb(skin),
        rgb(cloth),
        rgb(hair),
        rgb(accent),
        rgb(eyes),
        rgb(glow),
        rgb(boots),
    ]
}

const D_CLOTH: u32 = 0x607147;
const D_HAIR: u32 = 0x493325;
const D_ACCENT: u32 = 0xd5bb82;
const D_EYES: u32 = 0x527366;
const D_GLOW: u32 = 0xf5be52;
const D_BOOTS: u32 = 0x463a2b;
const REPTILE_EYE: u32 = 0xb89645;
const AQUA_EYE: u32 = 0x4e8294;

pub const PRESETS: [RacePreset; 18] = [
    kinfolk::HUMAN,
    kinfolk::ELF,
    kinfolk::DWARF,
    kinfolk::LIZARDFOLK,
    kinfolk::ORC,
    kinfolk::HALF_ORC,
    kinfolk::HALFLING,
    kinfolk::GNOME,
    kinfolk::GIANT,
    mythic::ANGEL,
    mythic::DEMON,
    mythic::DRAGONFOLK,
    mythic::MERFOLK,
    mythic::BEASTFOLK_DOG,
    mythic::BEASTFOLK_CAT,
    mythic::ELEMENTAL_EARTH,
    mythic::ELEMENTAL_FIRE,
    mythic::ELEMENTAL_WATER,
];

/// Curated palette swatches for New Game character customization (skin, cloth, hair, accent, eyes).
pub const SKIN_SWATCHES: [[u8; 3]; 8] = [
    rgb(0xe8c4a0),
    rgb(0xdab58a),
    rgb(0xc48b65),
    rgb(0x9b6645),
    rgb(0x6d4732),
    rgb(0x789356),
    rgb(0x5eaaa3),
    rgb(0xa45643),
];
pub const CLOTH_SWATCHES: [[u8; 3]; 8] = [
    rgb(0x607147),
    rgb(0x4b6a78),
    rgb(0x826343),
    rgb(0x7a4747),
    rgb(0x514548),
    rgb(0x8a7d56),
    rgb(0x3f5b48),
    rgb(0x6a5a82),
];
pub const HAIR_SWATCHES: [[u8; 3]; 8] = [
    rgb(0x493325),
    rgb(0x964b29),
    rgb(0xc7a358),
    rgb(0x292f25),
    rgb(0xd6d0b9),
    rgb(0x633e31),
    rgb(0x428898),
    rgb(0xe3a543),
];
