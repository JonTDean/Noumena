//! Mortal and terrestrial race presets (indices 0..9).

use super::{
    AQUA_EYE, D_ACCENT, D_BOOTS, D_CLOTH, D_EYES, D_GLOW, D_HAIR, REPTILE_EYE, RacePreset, pal,
};

pub(super) const HUMAN: RacePreset = RacePreset {
    id: "human",
    label: "Human",
    height: 1.0,
    width: 1.0,
    ears: "round",
    tail: "none",
    wings: "none",
    feature: "none",
    pattern: 0,
    seed: 0,
    colors: pal(0xc48b65, D_CLOTH, D_HAIR, D_ACCENT, D_EYES, D_GLOW, D_BOOTS),
};

pub(super) const ELF: RacePreset = RacePreset {
    id: "elf",
    label: "Elf",
    height: 1.07,
    width: 0.82,
    ears: "point",
    tail: "none",
    wings: "none",
    feature: "none",
    pattern: 0,
    seed: 1,
    colors: pal(
        0xdab58a, 0x657957, 0x633e31, D_ACCENT, AQUA_EYE, D_GLOW, D_BOOTS,
    ),
};

pub(super) const DWARF: RacePreset = RacePreset {
    id: "dwarf",
    label: "Dwarf",
    height: 0.74,
    width: 1.24,
    ears: "round",
    tail: "none",
    wings: "none",
    feature: "beard",
    pattern: 0,
    seed: 2,
    colors: pal(
        0xc78b68, 0x826343, 0x964b29, D_ACCENT, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const LIZARDFOLK: RacePreset = RacePreset {
    id: "lizardfolk",
    label: "Lizardfolk",
    height: 1.0,
    width: 1.02,
    ears: "fin",
    tail: "reptile",
    wings: "none",
    feature: "crest",
    pattern: 1,
    seed: 3,
    colors: pal(
        0x669254,
        0x826c46,
        0x487445,
        D_ACCENT,
        REPTILE_EYE,
        D_GLOW,
        D_BOOTS,
    ),
};

pub(super) const ORC: RacePreset = RacePreset {
    id: "orc",
    label: "Orc",
    height: 1.04,
    width: 1.22,
    ears: "point",
    tail: "none",
    wings: "none",
    feature: "tusks",
    pattern: 0,
    seed: 4,
    colors: pal(
        0x789356, 0x5c5941, 0x292f25, D_ACCENT, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const HALF_ORC: RacePreset = RacePreset {
    id: "half-orc",
    label: "Half-Orc",
    height: 1.02,
    width: 1.10,
    ears: "point",
    tail: "none",
    wings: "none",
    feature: "small-tusks",
    pattern: 0,
    seed: 5,
    colors: pal(
        0x91a07b, 0x6c6246, 0x3b392e, D_ACCENT, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const HALFLING: RacePreset = RacePreset {
    id: "halfling",
    label: "Halfling",
    height: 0.66,
    width: 0.95,
    ears: "round",
    tail: "none",
    wings: "none",
    feature: "none",
    pattern: 0,
    seed: 6,
    colors: pal(
        0xd4a174, 0x73834e, 0x6d472e, D_ACCENT, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const GNOME: RacePreset = RacePreset {
    id: "gnome",
    label: "Gnome",
    height: 0.62,
    width: 0.78,
    ears: "point",
    tail: "none",
    wings: "none",
    feature: "nose",
    pattern: 0,
    seed: 7,
    colors: pal(
        0xc4a18d, 0x647c83, 0xd6d0b9, D_ACCENT, D_EYES, D_GLOW, D_BOOTS,
    ),
};

pub(super) const GIANT: RacePreset = RacePreset {
    id: "giant",
    label: "Giant",
    height: 1.24,
    width: 1.18,
    ears: "round",
    tail: "none",
    wings: "none",
    feature: "brow",
    pattern: 0,
    seed: 8,
    colors: pal(
        0xaa8c74, 0x787154, 0x4e4538, D_ACCENT, D_EYES, D_GLOW, D_BOOTS,
    ),
};
