//! Directional temple ear attachment and 12 detailed ear shapes (`ear-geometry.js`).

use super::{HeadCanvas, resolve};
use crate::render::character::catalog::{CharacterSpec, parts::RenderOptions};
use crate::render::character::rig::Pose;

pub fn draw(
    i: usize,
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    g: &mut HeadCanvas<'_, '_>,
) {
    let m = resolve(spec, opts);
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let sides: &[f32] = if side { &[-sign] } else { &[-1.0, 1.0] };
    for &s in sides {
        let cx = if side {
            x + sign * m.ear_x
        } else {
            x + s * (m.temple - 0.15)
        };
        let cy = y + m.ear_y;
        let pt = |u: f32, v: f32| [cx + s * u, cy + v];
        if i < 3 || i == 11 {
            let w = match i {
                0 => 1.4,
                1 => 1.05,
                2 => 1.85,
                _ => 1.9,
            } * if side { 0.8 } else { 1.0 };
            let h = match i {
                0 => 2.2,
                1 => 1.65,
                2 => 2.9,
                _ => 2.1,
            };
            let top = if i == 11 { -2.5 } else { 0.0 };
            g.ellipse(cx, cy + top, w, h, 1, 190);
            g.clip(|g| {
                g.ellipse(cx - s * 0.12, cy + top - 0.15, w * 0.64, h * 0.76, 1, 245);
                g.ellipse(cx + s * 0.14, cy + top + 0.1, w * 0.36, h * 0.48, 1, 132);
                g.line(pt(-0.45, top - 1.05), pt(0.05, top - 0.6), 0.45, 1, 254);
                g.line(pt(-0.18, top - 0.4), pt(0.2, top + 0.6), 0.45, 1, 174);
                g.line(pt(0.1, top - 0.25), pt(0.35, top + 0.35), 0.4, 9, 150);
            });
            g.ellipse(cx - s * 0.2, cy + top + h * 0.72, w * 0.52, 0.55, 1, 228);
        } else if i == 8 || i == 9 {
            let top = (y - 9.0).max(2.7);
            let base_x = if side { cx } else { x + s * (m.temple - 0.6) };
            let tip_x = if side {
                cx + s * 2.4
            } else {
                x + s * (m.temple - 0.1)
            };
            g.poly(
                &[
                    [base_x - s * 1.6, y - 0.9],
                    [tip_x, top],
                    [base_x + s * 2.0, y + 0.2],
                ],
                1,
                183,
            );
            g.clip(|g| {
                g.poly(
                    &[
                        [base_x - s * 0.5, y - 1.0],
                        [tip_x, top + 2.0],
                        [base_x + s * 0.9, y - 0.5],
                    ],
                    10,
                    220,
                )
            });
            if i == 9 {
                for j in 0..3 {
                    let jf = j as f32;
                    g.line(
                        [tip_x + s * jf * 0.35, top + 1.3],
                        [
                            tip_x + s * (jf * 0.4 + 0.2),
                            (top - 0.5 + jf * 0.4).max(2.55),
                        ],
                        0.5,
                        3,
                        180,
                    );
                }
            }
        } else if i == 10 {
            g.ellipse(
                cx + s * 0.55,
                cy + 1.0,
                if side { 1.5 } else { 2.2 },
                4.8,
                3,
                145,
            );
            g.clip(|g| {
                g.ellipse(
                    cx + s * 0.25,
                    cy + 0.7,
                    if side { 0.8 } else { 1.3 },
                    3.6,
                    3,
                    228,
                )
            });
            g.line(pt(-0.3, -1.8), pt(0.4, 3.8), 0.5, 3, 245);
        } else {
            let len = match i {
                4 => 6.0,
                5 => 4.9,
                6 => 4.1,
                _ => 3.7,
            };
            let tip_y = match i {
                5 => -5.4,
                4 => -4.1,
                _ => -3.0,
            };
            g.poly(
                &[
                    pt(-0.65, -1.2),
                    pt(len, tip_y),
                    pt(2.5, 0.5),
                    pt(0.25, 2.3),
                    pt(-0.9, 1.0),
                ],
                1,
                193,
            );
            g.clip(|g| {
                g.poly(
                    &[
                        pt(0.0, -0.5),
                        pt(len - 1.4, tip_y + 1.1),
                        pt(1.5, 0.7),
                        pt(0.3, 1.35),
                    ],
                    1,
                    128,
                );
                g.line(pt(0.1, -0.8), pt(len - 1.0, tip_y + 0.8), 0.55, 1, 251);
                g.line(pt(-0.3, 0.1), pt(0.1, 1.4), 0.55, 1, 236);
                g.line(pt(0.25, -0.2), pt(0.55, 0.75), 0.4, 9, 150);
                g.line(pt(0.8, -0.6), pt(len - 1.6, tip_y + 1.2), 0.35, 9, 180);
            });
            if i == 6 || i == 7 {
                for j in 0..3 {
                    let jf = j as f32;
                    g.clip(|g| {
                        g.line(
                            pt(0.0, 1.4),
                            pt(1.8 + jf * 0.8, -0.2 - jf * 0.8),
                            0.5,
                            1,
                            248,
                        )
                    });
                    if i == 7 {
                        let [ex, ey] = pt(1.6 + jf * 0.7, -0.1 - jf * 0.7);
                        g.ellipse(ex, ey, 0.65, 0.55, 1, 224);
                    }
                }
            }
        }
    }
}
