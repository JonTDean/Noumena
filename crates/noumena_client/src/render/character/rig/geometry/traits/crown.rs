//! Head-mounted crown traits: crest, horns, and halo geometry.

use crate::render::character::rig::{MaskCanvas, Pose};

pub(super) fn draw_crest(i: usize, p: &Pose, up: f32, g: &mut MaskCanvas<'_>) {
    const HEIGHTS: [f32; 12] = [3.0, 8.0, 7.0, 6.0, 5.0, 4.0, 9.0, 7.0, 6.0, 8.0, 5.0, 9.0];
    let (x, y) = (p.x, p.head_y);
    let (mat, count) = (
        if i == 9 {
            6
        } else if i >= 10 {
            4
        } else {
            1
        },
        if i == 4 { 2 } else { 5 },
    );
    for j in 0..count {
        let cx = x + (j as f32 - (count - 1) as f32 * 0.5) * 2.1;
        let h = (HEIGHTS[i.min(11)] - (j & 1) as f32 * 1.2).min(up);
        g.poly(
            &[
                [cx - 1.7, y - 2.0],
                [
                    cx + if i == 2 {
                        2.0
                    } else if i == 10 {
                        1.0
                    } else {
                        0.0
                    },
                    y - h,
                ],
                [cx + 1.5, y - 2.0],
            ],
            mat,
            170 + j as u8 * 15,
        );
        g.clip(|g| g.line([cx, y - h + 1.0], [cx + 0.5, y - 2.0], 0.5, mat, 250));
    }
    if i == 3 || i == 5 {
        g.line([x - 5.0, y - 3.0], [x + 5.0, y - 3.0], 1.0, 4, 245);
    }
}

pub(super) fn draw_horns(i: usize, p: &Pose, up: f32, g: &mut MaskCanvas<'_>) {
    const H: [f32; 12] = [5.0, 10.0, 8.0, 6.0, 5.0, 9.0, 8.0, 7.0, 6.0, 9.0, 8.0, 4.0];
    let (x, y) = (p.x, p.head_y);
    let hh = H[i.min(11)].min(up);
    for s in [-1.0_f32, 1.0] {
        let (base, tip) = (
            [x + s * 4.0, y - 2.0],
            [
                x + s * if i == 4 {
                    8.0
                } else if i == 2 {
                    9.0
                } else {
                    6.0
                },
                y - hh,
            ],
        );
        if i == 3 || i == 4 {
            g.ellipse(
                x + s * 6.0,
                y - 4.0,
                2.6,
                if i == 4 { 2.3 } else { 3.0 },
                4,
                160,
            );
            g.clip(|g| g.ellipse(x + s * 6.0, y - 4.0, 1.6, 1.5, 4, 230));
        } else {
            g.poly(
                &[[base[0] - 1.0, base[1]], [base[0] + 1.2, base[1]], tip],
                if i == 10 { 8 } else { 4 },
                185,
            );
        }
        g.clip(|g| g.line(base, tip, 0.6, 4, 250));
        if matches!(i, 5 | 6 | 8) {
            for j in 0..3 {
                let jf = j as f32;
                g.line(
                    [x + s * (4.0 + jf * 0.5), y - 3.0 - jf * 1.6],
                    [x + s * (7.0 + jf), (y - 5.0 - jf * 1.5).max(2.6)],
                    0.8,
                    4,
                    220,
                );
            }
        }
        if i == 9 {
            for j in 0..4 {
                let jf = j as f32;
                g.clip(|g| {
                    g.line(
                        [x + s * 3.0, y - 3.0 - jf],
                        [x + s * 8.0, y - 4.0 - jf],
                        0.5,
                        4,
                        120,
                    )
                });
            }
        }
    }
}

pub(super) fn draw_halo(i: usize, p: &Pose, up: f32, g: &mut MaskCanvas<'_>) {
    let (x, y) = (p.x, p.head_y);
    let (cy, rx) = (
        (y - (up - 1.0).min(8.0)).max(4.5),
        5.0 + (i % 3) as f32 * 0.5,
    );
    for j in 0..16 {
        if (i == 3 && j % 3 == 0) || (i == 4 && j > 10) {
            continue;
        }
        let (a, b) = (
            j as f32 * std::f32::consts::PI / 8.0,
            (j + 1) as f32 * std::f32::consts::PI / 8.0,
        );
        g.line(
            [x + a.cos() * rx, cy + a.sin() * 1.6],
            [x + b.cos() * rx, cy + b.sin() * 1.6],
            if i == 7 { 0.9 } else { 0.55 },
            6,
            255,
        );
    }
    if i == 1 || i == 6 {
        g.line([x - rx, cy + 2.0], [x + rx, cy + 2.0], 0.5, 4, 230);
    }
    if i >= 2 && i != 3 && i != 4 {
        for j in 0..5 {
            let cx = x + (j as f32 - 2.0) * 2.2;
            if i == 2 || i == 9 {
                g.line([cx, cy - 0.4], [cx, (cy - 2.0).max(2.6)], 0.6, 6, 220);
            } else {
                g.ellipse(
                    cx,
                    cy + if i % 2 == 1 { 1.5 } else { -1.0 },
                    if i == 11 { 0.65 } else { 0.45 },
                    if i == 10 { 0.8 } else { 0.45 },
                    if i == 11 { 8 } else { 6 },
                    255,
                );
            }
        }
    }
    if i == 5 {
        g.poly(
            &[[x, cy - 1.0], [x + 2.0, cy + 2.0], [x - 2.0, cy + 2.0]],
            6,
            255,
        );
    }
}
