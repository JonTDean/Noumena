//! Hair, beard, moustache, and eyebrow override variants (7 regions × 12 designs).

mod back_top;
mod facial;
mod front_side;

use super::super::HeadCanvas;
use crate::render::character::catalog::Direction;
use crate::render::character::rig::Pose;

pub(super) fn braid(g: &mut HeadCanvas<'_, '_>, cx: f32, top: f32, bot: f32, w: f32) {
    g.line([cx, top], [cx, bot], w * 2.0, 3, 125);
    let steps = ((bot - top) / 1.4).max(1.0) as usize;
    for j in 0..steps {
        g.ellipse(
            cx + if j % 2 == 1 { 0.35 } else { -0.35 },
            top + j as f32 * 1.4,
            w,
            0.8,
            3,
            if j % 2 == 1 { 235 } else { 160 },
        );
    }
    g.line([cx - w, bot], [cx + w, bot], 0.7, 4, 220);
}

pub fn draw(part: &str, i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    match part {
        "hair_front" => front_side::draw_hair_front(i, p, g),
        "hair_back" => back_top::draw_hair_back(i, p, g),
        "hair_side" => front_side::draw_hair_side(i, p, g),
        "hair_top" => back_top::draw_hair_top(i, p, g),
        "beard" => facial::draw_beard(i, p, g),
        "moustache" => facial::draw_moustache(i, p, g),
        "eyebrows" => draw_eyebrows(i, p, g),
        _ => {}
    }
}

fn draw_eyebrows(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    if p.direction == Direction::North {
        return;
    }
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let front_sides: &[f32] = if side { &[sign] } else { &[-1.0, 1.0] };
    const EO: [f32; 12] = [3.7, 3.9, 4.0, 4.0, 4.1, 3.6, 3.0, 4.7, 4.2, 4.3, 3.8, 4.2];
    const EA: [f32; 12] = [0.0, 0.5, 1.2, 0.8, 0.3, 0.3, 0.2, 0.4, 0.6, 0.5, 0.3, 1.0];
    const EW: [f32; 12] = [
        0.65, 0.7, 0.7, 0.85, 1.25, 0.35, 0.7, 0.65, 0.8, 1.0, 0.7, 0.6,
    ];
    for &s in front_sides {
        let (inn, out, base, arch, w) = (x + s * 1.3, x + s * EO[i], y - 0.1, EA[i], EW[i]);
        let mid = (inn + out) * 0.5;
        g.line([inn, base], [mid, base - arch], w, 3, 120);
        g.line(
            [mid, base - arch],
            [
                out,
                base - if i == 3 || i == 11 { arch } else { arch * 0.3 },
            ],
            if i == 8 { w * 0.5 } else { w },
            3,
            145,
        );
        if i == 9 {
            for j in 0..4 {
                let px = inn + (out - inn) * j as f32 * 0.25;
                g.line([px, base], [px + s * 0.5, base - 1.3], 0.4, 3, 210);
            }
        }
        if i == 10 {
            g.clip(|g| {
                g.line(
                    [mid - 0.2, base - 1.0],
                    [mid + 0.1, base + 0.5],
                    0.55,
                    1,
                    220,
                )
            });
        }
    }
}
