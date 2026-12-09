//! Beard and moustache override variants (12 designs each).

use super::super::super::HeadCanvas;
use super::braid;
use crate::render::character::catalog::Direction;
use crate::render::character::rig::Pose;

pub(super) fn draw_beard(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    if p.direction == Direction::North {
        return;
    }
    let (x, y) = (p.x, p.head_y);
    const BD: [f32; 12] = [
        2.5, 4.0, 7.0, 6.5, 12.5, 11.0, 13.0, 12.0, 7.5, 5.0, 3.8, 7.0,
    ];
    let (d, top) = (BD[i], y + 6.0);
    match i {
        6 => {
            g.poly(
                &[
                    [x - 4.0, top],
                    [x + 4.0, top],
                    [x + 2.0, y + 11.0],
                    [x - 2.0, y + 11.0],
                ],
                3,
                145,
            );
            braid(g, x, y + 8.0, y + 13.0, 1.7);
        }
        7 => {
            for s in [-1.0_f32, 1.0] {
                braid(g, x + s * 2.0, top, y + 12.0, 1.3);
            }
        }
        8 => g.poly(
            &[
                [x - 1.8, top + 1.0],
                [x + 1.8, top + 1.0],
                [x + 1.0, y + d + 5.0],
                [x - 1.0, y + d + 5.0],
            ],
            3,
            155,
        ),
        11 => {
            for s in [-1.0_f32, 1.0] {
                g.poly(
                    &[
                        [x + s * 3.0, y + 3.0],
                        [x + s * 5.0, y + 4.0],
                        [x + s * 4.0, y + 11.0],
                        [x + s * 2.0, y + 9.0],
                    ],
                    3,
                    150,
                );
            }
        }
        10 => {
            for s in [-1.0_f32, 1.0] {
                g.line([x + s * 4.0, y + 4.0], [x + s * 3.0, y + 8.0], 1.6, 3, 140);
            }
            g.line([x - 3.0, y + 8.0], [x + 3.0, y + 8.0], 1.5, 3, 190);
        }
        9 => {
            g.line([x, y + 7.0], [x, y + 10.0], 1.5, 3, 220);
            for s in [-1.0_f32, 1.0] {
                g.line([x, y + 10.0], [x + s * 3.0, y + 8.0], 1.4, 3, 160);
            }
        }
        _ => {
            let bot = (top + d).min(y + 14.5);
            g.poly(
                &[
                    [x - 4.8, top - 1.0],
                    [x - 2.0, top + 1.0],
                    [x + 2.0, top + 1.0],
                    [x + 4.8, top - 1.0],
                    [x + 3.7, bot - 1.0],
                    [x + if i == 4 { 0.0 } else { 2.0 }, bot],
                    [x - 2.0, bot],
                    [x - 4.0, bot - 1.0],
                ],
                3,
                140,
            );
            g.clip(|g| g.ellipse(x - 0.6, top + d * 0.45, 3.0, d * 0.6, 3, 215));
            if i == 5 {
                g.poly(
                    &[
                        [x - 2.0, y + 10.0],
                        [x, y + 8.0],
                        [x + 2.0, y + 10.0],
                        [x + 3.0, y + 14.0],
                        [x, y + 12.0],
                        [x - 3.0, y + 14.0],
                    ],
                    3,
                    150,
                );
            }
        }
    }
}

pub(super) fn draw_moustache(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    if p.direction == Direction::North {
        return;
    }
    let (x, y) = (p.x, p.head_y);
    const MW: [f32; 12] = [2.8, 3.2, 3.5, 4.6, 3.4, 4.0, 3.0, 1.8, 4.2, 3.8, 3.6, 4.3];
    const MT: [f32; 12] = [0.45, 0.9, 1.1, 0.8, 1.3, 1.6, 0.7, 0.6, 1.0, 0.9, 1.1, 0.75];
    let (w, t, top) = (MW[i], MT[i], y + 4.9);
    let bend = if matches!(i, 3 | 8 | 11) {
        -1.0
    } else if i == 4 || i == 10 {
        2.0
    } else {
        0.8
    };
    for s in [-1.0_f32, 1.0] {
        g.line(
            [x + s * if i == 6 { 0.7 } else { 0.2 }, top],
            [x + s * w * 0.6, top + 0.4],
            t,
            3,
            155,
        );
        g.line(
            [x + s * w * 0.6, top + 0.4],
            [x + s * w, top + bend],
            t,
            3,
            130,
        );
        if i == 3 || i == 11 {
            g.clip(|g| g.ellipse(x + s * (w - 0.3), top + bend, 0.8, 0.7, 3, 230));
        }
        if i == 4 {
            g.line([x + s * w, top + 1.0], [x + s * w, y + 8.5], 1.2, 3, 170);
        }
        if i == 9 {
            for j in 0..3 {
                g.ellipse(
                    x + s * (1.0 + j as f32),
                    top + j as f32 * 0.3,
                    0.65,
                    0.5,
                    3,
                    if j % 2 == 1 { 115 } else { 235 },
                );
            }
        }
    }
}
