//! Wing and forearm fin trait geometry rasterization.

use super::super::body::BodyRegions;
use crate::render::character::catalog::ActionState;
use crate::render::character::rig::{MaskCanvas, Pose};

pub(super) fn draw_wings(i: usize, p: &Pose, g: &mut MaskCanvas<'_>) {
    const SPANS: [f32; 12] = [
        9.0, 17.0, 21.0, 18.0, 16.0, 11.0, 20.0, 15.0, 19.0, 14.0, 17.0, 16.0,
    ];
    let (x, y, hip_y) = (p.x, p.head_y, p.hip_y);
    let fly = p.state == ActionState::Flying;
    let (flap, span) = (
        if fly { p.cycle * 4.0 } else { 0.0 },
        (SPANS[i.min(11)] + if fly { p.pulse * 3.0 } else { 0.0 }).min(24.0),
    );
    for s in [-1.0_f32, 1.0] {
        let (tip, root, low) = (
            [x + s * span, y + 8.0 + flap],
            [x + s * 4.0, y + 10.0],
            [x + s * (span - 2.0), (hip_y + 2.0 - flap).min(59.0)],
        );
        g.poly(
            &[root, tip, low, [x + s * 5.0, hip_y - 1.0]],
            if i < 5 {
                4
            } else if i == 11 {
                6
            } else {
                1
            },
            155,
        );
        if i < 5 {
            for j in 0..6 {
                let jf = j as f32;
                g.line(
                    [root[0] + s * jf * 0.7, (root[1] + jf * 1.8).min(59.0)],
                    [
                        tip[0] - s * jf * 1.7,
                        (hip_y + 3.0 - jf * 0.8 - flap).min(59.0),
                    ],
                    if i == 4 { 2.2 } else { 1.5 },
                    4,
                    180 + j as u8 * 12,
                );
            }
        } else if i == 10 {
            for j in 0..4 {
                let jf = j as f32;
                g.poly(
                    &[
                        [x + s * (6.0 + jf * 2.0), y + 12.0 + jf],
                        [x + s * (span - jf), y + 8.0 + jf * 2.0],
                        [x + s * (10.0 + jf), hip_y - jf],
                    ],
                    4,
                    150 + j as u8 * 28,
                );
            }
        } else if i == 11 {
            for j in 0..4 {
                let jf = j as f32;
                g.poly(
                    &[
                        [x + s * 5.0, hip_y - jf],
                        [x + s * (span - jf * 2.0), y + 7.0 + jf * 2.0],
                        [x + s * (span - 4.0 - jf), hip_y - jf],
                    ],
                    6,
                    255,
                );
            }
        } else {
            for j in 0..4 {
                let jf = j as f32;
                g.clip(|g| {
                    g.line(
                        root,
                        [tip[0] - s * jf * 2.0, low[1] - jf * 3.0],
                        0.7,
                        if i == 9 { 4 } else { 1 },
                        250,
                    )
                });
            }
        }
        if i == 3 || i == 8 {
            g.line(root, tip, 1.1, 4, 235);
        }
    }
}

pub(super) fn draw_fins(i: usize, p: &Pose, regions: &BodyRegions, g: &mut MaskCanvas<'_>) {
    let x = p.x;
    for arm in ["left_arm", "right_arm"] {
        let Some(r) = regions.get(arm) else { continue };
        let (s, w) = (
            if r.b[0] >= x { 1.0 } else { -1.0 },
            2.3 + (i % 4) as f32 * 0.55,
        );
        g.poly(
            &[
                [r.b[0], r.b[1] - 2.0],
                [
                    (r.b[0] + s * w).clamp(3.0, 60.0),
                    r.b[1] - 4.0 - (i % 3) as f32,
                ],
                [r.c[0], r.c[1] - 1.0],
            ],
            if i == 10 { 4 } else { 1 },
            175,
        );
        for j in 0..3 {
            let jf = j as f32;
            g.clip(|g| {
                g.line(
                    r.c,
                    [r.b[0] + s * (w - jf * 0.5), r.b[1] - 3.0 + jf],
                    0.5,
                    if i == 11 { 4 } else { 1 },
                    250,
                )
            });
        }
        if matches!(i, 6 | 7 | 9) {
            g.ellipse(
                r.b[0] + s * w * 0.5,
                r.b[1] + i as f32 * 0.15,
                0.8,
                1.4,
                4,
                225,
            );
        }
    }
}
