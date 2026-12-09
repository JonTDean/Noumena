//! Skull landmarks and 12 jaw/forehead structures (`head-geometry.js`).

pub mod canvas;
mod cranium;
pub mod ears;
pub mod portrait;
pub mod variants;

pub use canvas::HeadCanvas;
pub use cranium::lower;

use crate::render::character::catalog::{CharacterSpec, parts::RenderOptions};
use crate::render::character::rig::Pose;

#[derive(Clone, Copy, Debug)]
pub struct Skull {
    pub id: &'static str,
    pub temple: f32,
    pub cheek: f32,
    pub jaw: f32,
    pub chin: f32,
    pub depth: f32,
    pub corner: f32,
    pub brow: f32,
    pub projection: f32,
    pub hinge: f32,
    pub eyes: f32,
    pub ear_x: f32,
    pub ear_y: f32,
    pub back: f32,
}

const ROWS: [(&str, [f32; 10]); 12] = [
    ("oval", [5.7, 5.8, 4.3, 2.0, 8.6, 5.7, 4.5, 2.9, -1.8, 2.6]),
    ("round", [6.1, 6.4, 5.1, 2.9, 8.0, 5.6, 4.6, 2.8, -2.2, 2.7]),
    (
        "square",
        [6.0, 6.0, 5.5, 3.5, 8.4, 6.8, 4.5, 3.7, -2.6, 2.65],
    ),
    (
        "broad",
        [6.7, 6.8, 5.7, 3.0, 8.2, 6.1, 4.8, 3.4, -2.8, 2.95],
    ),
    (
        "heart",
        [6.2, 5.8, 3.8, 1.6, 8.8, 5.4, 4.4, 2.4, -1.5, 2.65],
    ),
    (
        "diamond",
        [5.4, 6.3, 4.1, 1.9, 9.0, 5.5, 4.3, 3.2, -1.6, 2.55],
    ),
    ("long", [5.4, 5.3, 4.2, 2.3, 9.7, 7.1, 4.2, 3.0, -1.9, 2.4]),
    (
        "tapered",
        [5.5, 5.5, 3.5, 1.3, 9.2, 5.9, 4.1, 2.3, -1.3, 2.45],
    ),
    (
        "heavy-jaw",
        [6.1, 6.0, 6.1, 4.0, 9.3, 7.0, 4.7, 4.6, -3.0, 2.8],
    ),
    (
        "feline",
        [5.8, 6.4, 4.4, 2.5, 8.2, 5.2, 4.5, 4.0, -1.1, 2.9],
    ),
    (
        "canine",
        [5.7, 5.9, 4.6, 2.8, 9.0, 6.0, 4.6, 5.0, -1.5, 2.6],
    ),
    (
        "reptilian",
        [5.6, 6.1, 5.2, 3.6, 8.7, 6.5, 4.8, 5.4, -2.0, 2.75],
    ),
];

#[must_use]
pub fn resolve(spec: &CharacterSpec, opts: &RenderOptions) -> Skull {
    let default_id = if !opts.traits {
        "oval"
    } else {
        match spec.preset().id {
            "elf" | "elemental-water" => "tapered",
            "dwarf" | "elemental-earth" => "square",
            "orc" => "heavy-jaw",
            "half-orc" | "giant" => "broad",
            "halfling" => "round",
            "gnome" => "long",
            "demon" | "elemental-fire" => "diamond",
            "dragonfolk" | "lizardfolk" => "reptilian",
            "merfolk" => "heart",
            "beastfolk-cat" => "feline",
            "beastfolk-dog" => "canine",
            _ => "oval",
        }
    };
    let id = spec.variants.get("head").map_or(default_id, String::as_str);
    let (id, r) = ROWS
        .iter()
        .find(|(k, _)| *k == id)
        .copied()
        .unwrap_or(ROWS[0]);
    Skull {
        id,
        temple: r[0],
        cheek: r[1],
        jaw: r[2],
        chin: r[3],
        depth: r[4],
        corner: r[5],
        brow: r[6],
        projection: r[7],
        hinge: r[8],
        eyes: r[9],
        ear_x: -1.35 + (r[0] - 5.7) * 0.2,
        ear_y: 2.15,
        back: 4.8 + (r[0] - 5.7) * 0.4,
    }
}

pub fn forehead(m: &Skull, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let ds = if side { sign } else { 1.0 };
    let pts: [[f32; 2]; 7] = if side {
        [
            [-m.back, 0.0],
            [-m.back + 0.2, -2.8],
            [-2.3, -4.8],
            [0.5, -5.1],
            [m.brow - 1.0, -3.8],
            [m.brow, -1.0],
            [m.brow, 0.0],
        ]
    } else {
        [
            [-m.temple, 0.0],
            [-m.temple + 0.3, -2.6],
            [-m.temple * 0.6, -4.5],
            [0.0, -5.1],
            [m.temple * 0.6, -4.5],
            [m.temple - 0.3, -2.6],
            [m.temple, 0.0],
        ]
    };
    let mapped = pts.map(|[a, b]| [x + ds * a, y + b]);
    g.poly(&mapped, 1, 214);
    g.clip(|g| {
        g.ellipse(
            x + if side { -sign * 0.5 } else { -1.1 },
            y - 2.0,
            if side { 3.1 } else { m.temple * 0.6 },
            2.1,
            1,
            246,
        )
    });
}
