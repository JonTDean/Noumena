//! Back hair and top crown hair override variants (12 designs each).

use super::super::super::HeadCanvas;
use super::braid;
use crate::render::character::catalog::Direction;
use crate::render::character::rig::Pose;

pub(super) fn draw_hair_back(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let back = p.direction == Direction::North;
    let rx = if side { 5.0 } else { 6.0 };
    let sides: &[f32] = if side { &[-sign] } else { &[-1.0, 1.0] };
    const DEPTH: [f32; 12] = [
        5.0, 6.5, 8.0, 9.0, 13.0, 12.0, 9.0, 12.0, 11.0, 13.0, 13.0, 7.0,
    ];
    let d = DEPTH[i];
    if back {
        g.ellipse(
            x,
            y + 1.0,
            rx + if i == 1 { 0.5 } else { 0.0 },
            if d > 8.0 { 6.4 } else { d },
            3,
            145,
        );
        if (3..6).contains(&i) {
            g.poly(
                &[
                    [x - rx, y + 1.0],
                    [x + rx, y + 1.0],
                    [x + if i == 3 { rx } else { rx - 1.0 }, y + d],
                    [x - rx + 1.0, y + d],
                ],
                3,
                160,
            );
        }
    }
    if matches!(i, 3..=5) {
        for &s in sides {
            g.line(
                [x + s * 5.0, y + 1.0],
                [x + s * if i == 3 { 5.0 } else { 6.0 }, y + d],
                if i == 3 { 2.5 } else { 3.0 },
                3,
                160,
            );
            if i == 5 {
                for j in 0..5 {
                    g.ellipse(
                        x + s * (5.6 + (j & 1) as f32 * 0.6),
                        y + 3.0 + j as f32 * 2.0,
                        1.7,
                        1.6,
                        3,
                        160 + j as u8 * 12,
                    );
                }
            }
        }
    }
    if i == 6 || i == 7 {
        let cx = x - if side { sign } else { 1.0 } * if i == 6 { 6.5 } else { 5.0 };
        let top = y + if i == 6 { -1.0 } else { 5.0 };
        g.ellipse(cx, top, 2.0, 2.0, 3, 230);
        g.line([cx, top], [cx - 1.0, y + d], 3.0, 3, 160);
    }
    if i == 8 {
        for s in [-1.0_f32, 1.0] {
            g.ellipse(x + s * 6.0, y + 2.0, 2.0, 2.6, 3, 225);
            g.line([x + s * 6.0, y + 3.0], [x + s * 7.0, y + 11.0], 2.5, 3, 160);
        }
    }
    if i == 9 {
        braid(
            g,
            x - if side { sign * 5.5 } else { 0.0 },
            y + 4.0,
            y + 13.0,
            1.4,
        );
    }
    if i == 10 {
        for s in [-1.0_f32, 1.0] {
            braid(g, x + s * 5.5, y + 3.0, y + 13.0, 1.0);
        }
    }
    if i == 11 {
        let bx = x - if side { sign * 5.0 } else { 0.0 };
        g.ellipse(bx, y + 3.0, 3.0, 3.0, 3, 130);
        g.ellipse(bx - 0.4, y + 2.5, 1.8, 1.8, 3, 230);
    }
}

pub(super) fn draw_hair_top(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    let (x, y, side) = (p.x, p.head_y, p.side);
    let rx = if side { 5.0 } else { 6.0 };
    const TOPS: [f32; 12] = [4.0, 6.0, 5.6, 5.8, 7.0, 6.8, 6.4, 5.9, 6.7, 7.0, 5.4, 6.9];
    let top = TOPS[i];
    if i == 0 {
        g.poly(
            &[
                [x - rx, y - 2.0],
                [x - rx + 0.5, y - 6.4],
                [x + rx - 0.5, y - 6.4],
                [x + rx, y - 2.0],
            ],
            3,
            160,
        );
    } else if i == 6 || i == 7 {
        for j in -2i32..=2 {
            g.ellipse(
                x + j as f32 * 2.0,
                y - 3.8 - (j & 1) as f32 * if i == 6 { 1.2 } else { 0.6 },
                1.9,
                if i == 6 { 2.2 } else { 1.7 },
                3,
                (155 + j * 12) as u8,
            );
        }
    } else if i == 8 || i == 9 {
        g.ellipse(x, y - 3.0, rx, 2.8, 3, 145);
        g.ellipse(
            x + if i == 9 { 1.6 } else { 0.0 },
            y - 4.8,
            if i == 9 { 1.6 } else { 2.5 },
            2.1,
            3,
            210,
        );
    } else if i == 11 {
        for j in -2i32..=2 {
            let f = j as f32;
            g.poly(
                &[
                    [x + f * 2.0 - 1.4, y - 2.0],
                    [x + f * 2.0 + 0.5, y - top + f.abs() * 0.3],
                    [x + f * 2.0 + 1.4, y - 2.0],
                ],
                3,
                (160 + j * 15) as u8,
            );
        }
    } else {
        g.poly(
            &[
                [x - rx, y - 2.0],
                [x - rx + 0.4, y - top + 1.3],
                [x + if i == 2 { -2.0 } else { 0.0 }, y - top],
                [x + rx - 1.0, y - top + if i == 5 { 2.5 } else { 1.0 }],
                [x + rx, y - 2.0],
            ],
            3,
            160,
        );
    }
    g.clip(|g| g.ellipse(x - 1.5, y - 3.8, rx - 1.0, 1.5, 3, 235));
    if i == 10 {
        for j in -3..=3 {
            g.ellipse(
                x + j as f32 * 1.5,
                y - 3.5,
                1.0,
                0.8,
                3,
                if j % 2 != 0 { 130 } else { 230 },
            );
        }
    }
}
