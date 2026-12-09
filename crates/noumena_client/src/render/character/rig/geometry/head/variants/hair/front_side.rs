//! Front fringe and side-lock hair override variants (12 designs each).

use super::super::super::HeadCanvas;
use super::braid;
use crate::render::character::catalog::Direction;
use crate::render::character::rig::Pose;

pub(super) fn draw_hair_front(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    if p.direction == Direction::North {
        return;
    }
    let (x, y, side) = (p.x, p.head_y, p.side);
    let rx = if side { 5.0 } else { 6.0 };
    if i == 2 || i == 3 {
        for s in [-1.0_f32, 1.0] {
            g.poly(
                &[
                    [x, y - 4.0],
                    [x + s * (rx - 1.0), y - 4.0],
                    [x + s * rx, y + if i == 3 { 2.0 } else { 0.0 }],
                    [x + s * if i == 3 { 3.0 } else { 2.0 }, y - 1.0],
                ],
                3,
                155,
            );
        }
    } else if i == 9 {
        for j in -3..=3 {
            g.ellipse(
                x + j as f32 * 1.4,
                y - 1.3,
                1.0,
                0.75,
                3,
                if j % 2 != 0 { 130 } else { 230 },
            );
        }
    } else if i == 10 {
        for j in -2i32..=2 {
            g.ellipse(
                x + j as f32 * 2.0,
                y - 2.0 + (j & 1) as f32 * 0.5,
                1.5,
                1.5,
                3,
                (160 + j * 15) as u8,
            );
        }
    } else if i == 11 {
        for j in -2i32..=2 {
            let f = j as f32;
            g.poly(
                &[
                    [x + f * 2.0 - 1.0, y - 1.0],
                    [x + f * 2.0 + 0.2, y - 5.6 + f.abs() * 0.5],
                    [x + f * 2.0 + 1.5, y - 1.0],
                ],
                3,
                (150 + j * 15) as u8,
            );
        }
    } else {
        const TIPS: [f32; 9] = [-1.0, 1.0, 0.0, 0.0, 1.0, 0.3, 1.3, -3.0, 1.8];
        let tip = TIPS.get(i).copied().unwrap_or(0.0);
        g.poly(
            &[
                [x - rx + 1.0, y - 3.5],
                [x + rx - 1.0, y - 4.0],
                [x + rx - 1.0, y + tip],
                [
                    x + if i == 1 { 2.0 } else { 0.0 },
                    y + if i == 8 { 1.8 } else { -1.0 },
                ],
                [x - rx + 1.0, y + if i == 4 { 1.0 } else { -1.0 }],
            ],
            3,
            155,
        );
        if i == 7 {
            g.poly(
                &[
                    [x - 3.0, y - 2.0],
                    [x - 2.0, y - 6.6],
                    [x + 3.0, y - 5.0],
                    [x + 4.0, y - 2.0],
                ],
                3,
                205,
            );
        }
    }
    for j in -2..=2 {
        let f = j as f32;
        g.clip(|g| {
            g.line(
                [x + f * 1.8, y - 3.6],
                [x + f * 1.6 + if i == 1 { 1.8 } else { 0.4 }, y + 0.7],
                if i == 6 { 0.35 } else { 0.55 },
                3,
                if j % 2 != 0 { 105 } else { 245 },
            )
        });
    }
    if i == 5 {
        for j in -2..=2 {
            let f = j as f32;
            g.poly(
                &[
                    [x + f * 2.0 - 0.6, y - 1.0],
                    [x + f * 2.0 + 0.6, y - 1.0],
                    [x + f * 2.0, y + 0.8],
                ],
                3,
                130,
            );
        }
    }
}

pub(super) fn draw_hair_side(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let rx = if side { 5.0 } else { 6.0 };
    let sides: &[f32] = if side { &[-sign] } else { &[-1.0, 1.0] };
    const SD: [f32; 12] = [3.0, 4.4, 7.5, 2.4, 8.5, 7.2, 6.5, 9.5, 8.0, 1.4, 6.0, 5.5];
    const SW: [f32; 12] = [1.1, 1.3, 1.6, 0.85, 1.8, 1.7, 1.9, 1.2, 1.5, 0.7, 2.5, 1.7];
    for &s in sides {
        let (cx, d, w) = (x + s * (rx - 0.4), SD[i], SW[i]);
        if i == 7 {
            braid(g, cx, y - 1.0, y + d, 1.0);
            continue;
        }
        if i == 6 || i == 8 {
            for j in 0..4 {
                g.ellipse(
                    cx + s * (j & 1) as f32 * 0.5,
                    y + j as f32 * d * 0.25,
                    w,
                    1.5,
                    3,
                    130 + j as u8 * 25,
                );
            }
        } else {
            g.poly(
                &[
                    [cx - s * w, y - 3.0],
                    [cx + s * w, y - 2.0],
                    [cx + s * if i == 1 { 0.0 } else { w }, y + d],
                    [cx - s * w * 0.6, y + d - 0.7],
                ],
                3,
                140,
            );
        }
        if i == 5 || i == 11 {
            for j in 0..3 {
                g.line(
                    [cx, y + j as f32 * 1.7],
                    [cx + s * 1.8, y + j as f32 * 1.7 + 1.4],
                    0.6,
                    3,
                    210,
                );
            }
        }
    }
}
