//! Facial region override variants (eyes, nose, mouth, ears, forehead, teeth × 12).

mod eyes;
mod mouth;
mod nose;

use super::super::{HeadCanvas, ears};
use crate::render::character::catalog::{CharacterSpec, parts::RenderOptions};
use crate::render::character::rig::Pose;

pub fn draw(
    part: &str,
    i: usize,
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    g: &mut HeadCanvas<'_, '_>,
) {
    match part {
        "eyes" => eyes::draw(i, p, g),
        "nose" => nose::draw(i, p, g),
        "mouth" => mouth::draw_mouth(i, p, g),
        "ears" => ears::draw(i, spec, p, opts, g),
        "forehead" => draw_forehead(i, p, g),
        "teeth" => mouth::draw_teeth(i, p, g),
        _ => {}
    }
}

fn draw_forehead(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    let (x, y, side) = (p.x, p.head_y, p.side);
    let rx = if side { 5.0 } else { 6.0 };
    const FW: [f32; 12] = [6.0, 6.5, 4.8, 5.7, 6.0, 5.6, 6.0, 5.5, 6.0, 6.0, 6.2, 5.9];
    const FT: [f32; 12] = [5.0, 4.6, 5.2, 6.2, 3.5, 5.5, 4.0, 5.8, 5.2, 5.0, 4.5, 5.4];
    let (w, top) = (if side { FW[i] * 0.82 } else { FW[i] }, FT[i]);
    g.poly(
        &[
            [x - rx, y],
            [x - w, y - 2.0],
            [x - w * 0.6, y - top],
            [x + w * 0.6, y - top + if i == 5 { 1.8 } else { 0.0 }],
            [x + w, y - 2.0],
            [x + rx, y],
        ],
        1,
        205,
    );
    g.clip(|g| g.ellipse(x - 1.2, y - 2.4, w * 0.65, top * 0.45, 1, 250));
    if i == 7 || i == 8 {
        g.clip(|g| {
            g.poly(
                &[[x, y - top], [x + w, y - 2.0], [x + w, y], [x + 1.0, y]],
                1,
                145,
            )
        });
    }
    if i == 9 || i == 10 {
        for j in 0..if i == 9 { 3 } else { 1 } {
            g.line(
                [x - 3.5, y - 1.4 - j as f32],
                [x + 3.5, y - 1.4 - j as f32],
                if i == 10 { 1.2 } else { 0.45 },
                1,
                115,
            );
        }
    }
    if i == 11 {
        g.clip(|g| {
            for a in -2..=2 {
                for b in 0..3 {
                    g.ellipse(
                        x + a as f32 * 1.8 + (b & 1) as f32 * 0.7,
                        y - 1.0 - b as f32 * 1.3,
                        0.65,
                        0.4,
                        1,
                        130,
                    );
                }
            }
        });
    }
}
