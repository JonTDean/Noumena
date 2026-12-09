//! Mythic, beastfolk, and elemental race presets (indices 9..18).

use super::{AQUA_EYE, D_ACCENT, D_BOOTS, D_EYES, D_GLOW, REPTILE_EYE, RacePreset, pal};

pub(super) const ANGEL: RacePreset = RacePreset {
    id: "angel",
    label: "Angel",
    height: 1.03,
    width: 0.94,
    ears: "round",
    tail: "none",
    wings: "feather",
    feature: "halo",
    pattern: 0,
    seed: 9,
    colors: pal(
        0xd6b98c, 0xb4b58c, 0xc7a358, 0xf0e5cb, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const DEMON: RacePreset = RacePreset {
    id: "demon",
    label: "Demon",
    height: 1.02,
    width: 0.98,
    ears: "point",
    tail: "spade",
    wings: "bat",
    feature: "horns",
    pattern: 0,
    seed: 10,
    colors: pal(
        0xa45643, 0x514548, 0x342a2b, 0xd9bf8b, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const DRAGONFOLK: RacePreset = RacePreset {
    id: "dragonfolk",
    label: "Dragonfolk",
    height: 1.06,
    width: 1.13,
    ears: "fin",
    tail: "reptile",
    wings: "bat",
    feature: "horns",
    pattern: 1,
    seed: 11,
    colors: pal(
        0x9d7951,
        0x58685b,
        0x71553c,
        D_ACCENT,
        REPTILE_EYE,
        D_GLOW,
        D_BOOTS,
    ),
};

pub(super) const MERFOLK: RacePreset = RacePreset {
    id: "merfolk",
    label: "Merfolk",
    height: 1.0,
    width: 0.91,
    ears: "fin",
    tail: "optional",
    wings: "none",
    feature: "fin",
    pattern: 1,
    seed: 12,
    colors: pal(
        0x5eaaa3, 0x8b865a, 0x285d61, D_ACCENT, AQUA_EYE, D_GLOW, D_BOOTS,
    ),
};

pub(super) const BEASTFOLK_DOG: RacePreset = RacePreset {
    id: "beastfolk-dog",
    label: "Dog Beastfolk",
    height: 0.98,
    width: 1.02,
    ears: "floppy",
    tail: "bush",
    wings: "none",
    feature: "muzzle",
    pattern: 2,
    seed: 13,
    colors: pal(
        0xaf7544, 0x65734b, 0x70492e, 0xe6c796, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const BEASTFOLK_CAT: RacePreset = RacePreset {
    id: "beastfolk-cat",
    label: "Cat Beastfolk",
    height: 0.96,
    width: 0.89,
    ears: "cat",
    tail: "cat",
    wings: "none",
    feature: "muzzle",
    pattern: 2,
    seed: 14,
    colors: pal(
        0xcc9c5d,
        0x6b7a62,
        0x8a5e36,
        0xe5cf9c,
        REPTILE_EYE,
        D_GLOW,
        D_BOOTS,
    ),
};

pub(super) const ELEMENTAL_EARTH: RacePreset = RacePreset {
    id: "elemental-earth",
    label: "Earth Elemental",
    height: 1.05,
    width: 1.22,
    ears: "none",
    tail: "none",
    wings: "none",
    feature: "crag",
    pattern: 3,
    seed: 15,
    colors: pal(
        0x8b8d73, 0x66714b, 0x636e52, 0xc7b789, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const ELEMENTAL_FIRE: RacePreset = RacePreset {
    id: "elemental-fire",
    label: "Fire Elemental",
    height: 1.04,
    width: 0.98,
    ears: "none",
    tail: "none",
    wings: "none",
    feature: "flame",
    pattern: 4,
    seed: 16,
    colors: pal(
        0xbd6433, 0x64543b, 0xe3a543, 0xf4cb62, 0x402d23, 0xffd977, D_BOOTS,
    ),
};

pub(super) const ELEMENTAL_WATER: RacePreset = RacePreset {
    id: "elemental-water",
    label: "Water Elemental",
    height: 1.03,
    width: 0.96,
    ears: "fin",
    tail: "none",
    wings: "none",
    feature: "wave",
    pattern: 5,
    seed: 17,
    colors: pal(
        0x68a9b8, 0x647d77, 0x428898, 0xb5ded6, D_EYES, D_GLOW, D_BOOTS,
    ),
};
