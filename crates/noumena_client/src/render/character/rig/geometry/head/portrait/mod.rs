//! Shared face and directional hair geometry (`portrait.js`).

mod eyes_nose;
mod hair;
mod mouth_brows;

use super::{HeadCanvas, ears, forehead, lower, resolve};
use crate::render::character::catalog::{CharacterSpec, Direction, Sex, parts::RenderOptions};
use crate::render::character::rig::Pose;

pub fn draw(spec: &CharacterSpec, p: &Pose, opts: &RenderOptions, g: &mut HeadCanvas<'_, '_>) {
    let preset = spec.preset();
    let back = p.direction == Direction::North;
    let rx = if p.side { 5.0 } else { 6.0 };
    let traits = opts.traits;
    let eye_style = if traits && matches!(preset.id, "lizardfolk" | "dragonfolk" | "beastfolk-cat")
    {
        "slit"
    } else if traits && preset.id.starts_with("elemental-") {
        "glow"
    } else {
        "round"
    };
    let nose_style = if traits && matches!(preset.feature, "tusks" | "small-tusks" | "brow") {
        "broad"
    } else if traits && preset.feature == "nose" {
        "button"
    } else {
        "straight"
    };
    let hair_style = if preset.id == "halfling" {
        "wavy"
    } else if preset.id == "elf" || spec.sex == Sex::Female {
        "swept"
    } else {
        "cropped"
    };
    if !back {
        draw_rear_hair(spec, p, opts, hair_style, rx, g);
    }
    let skull = resolve(spec, opts);
    g.use_part("head", spec, opts);
    lower(&skull, p, g);
    g.use_part("forehead", spec, opts);
    forehead(&skull, p, g);
    g.use_part("ears", spec, opts);
    let ear_idx = match if traits { preset.ears } else { "round" } {
        "round" => Some(0),
        "point" => Some(3),
        "fin" => Some(6),
        "cat" => Some(8),
        "floppy" => Some(10),
        _ => None,
    };
    if let Some(ei) = ear_idx {
        ears::draw(ei, spec, p, opts, g);
    }
    if back {
        draw_rear_hair(spec, p, opts, hair_style, rx, g);
    }
    if !back {
        eyes_nose::draw_eyes(spec, p, opts, eye_style, g);
        eyes_nose::draw_nose(spec, p, opts, nose_style, g);
        mouth_brows::draw_mouth_and_teeth(spec, p, opts, g);
    }
    hair::draw_hair(spec, p, opts, hair_style, rx, g);
    if !back {
        mouth_brows::draw_beard_moustache_brows(spec, p, opts, g);
    }
}

fn draw_rear_hair(
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    hair_style: &str,
    rx: f32,
    g: &mut HeadCanvas<'_, '_>,
) {
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let back = p.direction == Direction::North;
    g.use_part("hair_back", spec, opts);
    if back {
        g.ellipse(x, y + 1.6, rx + 0.2, 6.5, 3, 160);
        g.clip(|g| g.ellipse(x - 1.3, y, rx - 1.0, 4.8, 3, 225));
        for i in -2..=2 {
            let f = i as f32;
            g.clip(|g| {
                g.line(
                    [x + f * 1.5, y - 3.0],
                    [x + f * 1.8, y + 7.0],
                    0.5,
                    3,
                    if i % 2 != 0 { 95 } else { 245 },
                )
            });
        }
    }
    if hair_style == "wavy" {
        let sides: &[f32] = if side { &[-sign] } else { &[-1.0, 1.0] };
        for &s in sides {
            for j in 0..3 {
                g.ellipse(
                    x + s * (5.3 + (j & 1) as f32 * 0.4),
                    y + 3.0 + j as f32 * 1.5,
                    1.6,
                    1.7,
                    3,
                    140 + j as u8 * 30,
                );
            }
        }
    }
}
