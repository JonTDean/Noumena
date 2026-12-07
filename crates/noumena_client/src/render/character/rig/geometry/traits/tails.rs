//! Tail trait geometry (optional merfolk swimming tail and 12 articulated tail styles).

use crate::render::character::catalog::{ActionState, CharacterSpec};
use crate::render::character::rig::{MaskCanvas, Pose};

pub(super) fn draw_tail(i: usize, spec: &CharacterSpec, p: &Pose, g: &mut MaskCanvas<'_>) {
    let (x, hip_y) = (p.x, p.hip_y);
    if spec.preset().tail == "optional" && spec.swimming_tail {
        let (bend, wide) = (
            if p.state == ActionState::Swimming {
                p.cycle * 4.0
            } else {
                0.0
            },
            7.0 + i as f32 * 0.3,
        );
        g.poly(
            &[
                [x - 5.0, hip_y],
                [x + 5.0, hip_y],
                [x + 2.0 + bend, 55.0],
                [x + wide + bend, 57.0],
                [x + bend, 60.0],
                [x - wide + bend, 57.0],
                [x - 2.0 + bend, 55.0],
            ],
            1,
            200,
        );
        g.clip(|g| g.line([x - 1.0, hip_y], [x + bend, 57.0], 0.8, 1, 250));
        for j in 0..4 {
            g.clip(|g| {
                g.line(
                    [x + bend, 56.0],
                    [x + bend + (j as f32 - 1.5) * wide * 0.5, 58.0],
                    0.5,
                    4,
                    250,
                )
            });
        }
        g.clip(|g| {
            g.line(
                [x - 3.0, hip_y + 2.0 + i as f32 * 0.25],
                [x + 3.0, hip_y + 2.0 + i as f32 * 0.25],
                0.8,
                1,
                120,
            )
        });
        return;
    }
    let s = if p.side { -p.sign } else { 1.0 };
    let (tip, mid) = (
        [
            x + s * (12.0 + (i % 4) as f32 * 2.0),
            hip_y + if i == 7 { -3.0 } else { 4.0 },
        ],
        [x + s * 9.0, hip_y + 5.0],
    );
    g.line(
        [x, hip_y],
        mid,
        if i == 5 {
            5.0
        } else if i == 1 {
            4.0
        } else {
            2.8
        },
        1,
        170,
    );
    g.line(
        mid,
        tip,
        if i == 5 {
            4.0
        } else if i == 6 {
            1.7
        } else {
            2.3
        },
        1,
        205,
    );
    g.clip(|g| g.line([x + 1.0, hip_y], [mid[0], mid[1] - 1.0], 0.7, 1, 250));
    if i == 4 {
        g.poly(
            &[
                [tip[0] - 3.0, tip[1]],
                [tip[0] + 3.0, tip[1]],
                [tip[0], tip[1] - 5.0],
            ],
            1,
            235,
        );
    }
    if i == 7 {
        g.ellipse(tip[0] - s, tip[1], 2.2, 2.2, 1, 150);
    }
    if matches!(i, 3 | 8 | 10) {
        for j in 0..4 {
            let jf = j as f32;
            g.poly(
                &[
                    [x + s * (7.0 + jf * 2.0), hip_y + 4.0],
                    [
                        x + s * (8.0 + jf * 2.0),
                        hip_y - if i == 10 { 1.0 } else { 0.0 },
                    ],
                    [x + s * (9.0 + jf * 2.0), hip_y + 4.0],
                ],
                if i == 10 { 4 } else { 1 },
                160 + j as u8 * 22,
            );
        }
    }
    if i == 9 {
        g.poly(
            &[
                mid,
                [tip[0] + s * 3.0, tip[1] - 4.0],
                [tip[0], tip[1] + 2.0],
            ],
            4,
            190,
        );
    }
    if i == 11 {
        for j in 0..3 {
            let jf = j as f32;
            g.line(
                [mid[0], mid[1] - jf],
                [tip[0] + s * jf, tip[1] - jf * 2.0],
                0.8,
                4,
                240,
            );
        }
    }
    if i == 2 {
        for j in 0..5 {
            let jf = j as f32;
            g.clip(|g| {
                g.line(
                    [x + s * (5.0 + jf * 2.0), hip_y + 1.0],
                    [x + s * (5.0 + jf * 2.0), hip_y + 5.0],
                    0.5,
                    1,
                    120,
                )
            });
        }
    }
}
