//! Geometry modules for the 7 group features: wings, tail, crest, horns, halo, fins, mantle.

mod crown;
mod tails;
mod wings;

use super::body::BodyRegions;
use crate::render::character::catalog::{CharacterSpec, variants};
use crate::render::character::rig::{MaskCanvas, Pose};

#[must_use]
pub fn trait_index(part: &str, spec: &CharacterSpec) -> Option<usize> {
    if let Some(id) = spec.variants.get(part) {
        return variants::variant_index(part, id);
    }
    let p = spec.preset();
    let native = match part {
        "wings" => match p.wings {
            "feather" => Some(1),
            "bat" => Some(6),
            _ => None,
        },
        "tail" => match p.tail {
            "reptile" => Some(2),
            "spade" => Some(4),
            "bush" => Some(5),
            "cat" => Some(6),
            "optional" if spec.swimming_tail => Some(9),
            _ => None,
        },
        "crest" => match p.feature {
            "crest" => Some(0),
            "fin" => Some(3),
            "crag" => Some(8),
            "flame" => Some(9),
            "wave" => Some(10),
            _ => None,
        },
        "horns" if p.feature == "horns" => Some(0),
        "halo" if p.feature == "halo" => Some(0),
        "fins" if matches!(p.id, "merfolk" | "lizardfolk" | "elemental-water") => Some(1),
        "elemental_mantle" => match p.id {
            "elemental-earth" => Some(1),
            "elemental-fire" => Some(4),
            "elemental-water" => Some(6),
            _ => None,
        },
        _ => None,
    };
    native.or_else(|| {
        spec.outfit
            .get(part)
            .filter(|v| v.as_str() != "none")
            .map(|_| 0)
    })
}

pub fn shape(
    part: &str,
    i: usize,
    spec: &CharacterSpec,
    p: &Pose,
    regions: &BodyRegions,
    g: &mut MaskCanvas<'_>,
) {
    let up = (p.head_y - 2.5).min(11.0);
    match part {
        "wings" => wings::draw_wings(i, p, g),
        "tail" => tails::draw_tail(i, spec, p, g),
        "crest" => crown::draw_crest(i, p, up, g),
        "horns" => crown::draw_horns(i, p, up, g),
        "halo" => crown::draw_halo(i, p, up, g),
        "fins" => wings::draw_fins(i, p, regions, g),
        "elemental_mantle" => draw_mantle(i, p, g),
        _ => {}
    }
}

fn draw_mantle(i: usize, p: &Pose, g: &mut MaskCanvas<'_>) {
    let (x, y, hip_y) = (p.x, p.head_y, p.hip_y);
    for s in [-1.0_f32, 1.0] {
        for j in 0..4 {
            let (jf, cx) = (j as f32, x + s * (p.shoulders + 2.5 + (j & 1) as f32));
            let cy = (y + 12.0 + jf * (hip_y - y - 12.0).max(3.0) / 3.0).min(56.0);
            let mat = if (3..=5).contains(&i) || i == 9 {
                6
            } else if i == 8 {
                8
            } else {
                1
            };
            if i < 3 || i == 8 || i == 10 {
                g.poly(
                    &[
                        [cx - 1.7, cy],
                        [cx + (j & 1) as f32, cy - 2.0 - (i % 3) as f32 * 0.4],
                        [cx + 1.8, cy + 1.0],
                        [cx, cy + 2.0],
                    ],
                    mat,
                    160 + j as u8 * 25,
                );
            } else if i < 6 {
                g.poly(
                    &[
                        [cx - 1.5, cy + 2.0],
                        [cx + s * (1.0 + jf * 0.3), cy - 4.0 - (i - 3) as f32],
                        [cx + 1.3, cy + 1.0],
                    ],
                    mat,
                    255,
                );
            } else {
                g.ellipse(
                    cx,
                    cy,
                    1.2 + (i & 1) as f32 * 0.4,
                    1.8,
                    mat,
                    200 + j as u8 * 12,
                );
                if i == 6 || i == 11 {
                    g.line([cx, cy - 2.0], [cx + s * 2.0, cy - 3.0], 0.6, 4, 235);
                }
            }
            if i == 10 {
                g.line([cx, cy - 1.0], [cx, cy + 1.0], 0.5, 6, 255);
                g.line([cx - 0.6, cy], [cx + 0.6, cy - 0.5], 0.5, 6, 255);
            }
        }
    }
}
