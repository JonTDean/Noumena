//! Default portrait side, crown, and front hair rendering.

use super::super::HeadCanvas;
use crate::render::character::catalog::{CharacterSpec, Direction, parts::RenderOptions};
use crate::render::character::rig::Pose;

pub(super) fn draw_hair(
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    hair_style: &str,
    rx: f32,
    g: &mut HeadCanvas<'_, '_>,
) {
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let back = p.direction == Direction::North;
    let sides: &[f32] = if side { &[-sign] } else { &[-1.0, 1.0] };
    g.use_part("hair_side", spec, opts);
    for &s in sides {
        g.ellipse(x + s * (rx - 0.5), y + 0.1, 1.35, 3.7, 3, 125);
        g.clip(|g| {
            g.line(
                [x + s * (rx - 0.8), y - 2.0],
                [x + s * (rx - 0.5), y + 3.0],
                0.55,
                3,
                245,
            )
        });
    }
    g.use_part("hair_top", spec, opts);
    if hair_style == "wavy" {
        for i in -2i32..=2 {
            g.ellipse(
                x + i as f32 * 2.0,
                y - 4.0 + (i.abs() & 1) as f32 * 0.4,
                2.0,
                2.4,
                3,
                (150 + i * 15) as u8,
            );
        }
    } else {
        g.poly(
            &[
                [x - rx - 0.3, y - 2.0],
                [x - rx + 0.5, y - 5.0],
                [x - 2.0, y - 6.5],
                [x + 2.0, y - 6.0],
                [x + rx, y - 4.7],
                [x + rx + 0.4, y - 2.0],
            ],
            3,
            170,
        );
    }
    g.clip(|g| g.ellipse(x - 1.5, y - 4.2, rx - 1.0, 1.7, 3, 240));
    for i in -2..=2 {
        let f = i as f32;
        g.clip(|g| {
            g.line(
                [x + f * 1.7, y - 6.0],
                [x + f * 2.0 + 0.7, y - 2.0],
                0.5,
                3,
                if i % 2 != 0 { 110 } else { 255 },
            )
        });
    }
    g.use_part("hair_front", spec, opts);
    if !back {
        if hair_style == "swept" {
            g.poly(
                &[
                    [x - rx, y - 3.5],
                    [x + rx - 1.0, y - 4.0],
                    [x + rx - 0.3, y - 1.0],
                    [x + 2.0, y - 0.2],
                    [x + 1.0, y - 0.8],
                    [x - 2.0, y + 0.2],
                    [x - 1.0, y - 1.3],
                    [x - rx, y - 1.0],
                ],
                3,
                170,
            );
            for i in 0..4 {
                let f = i as f32;
                g.clip(|g| {
                    g.line(
                        [x - 4.0 + f * 2.0, y - 3.0],
                        [x - 1.0 + f * 1.4, y - 0.8],
                        0.5,
                        3,
                        if i % 2 != 0 { 105 } else { 250 },
                    )
                });
            }
        } else if hair_style == "wavy" {
            for i in -2i32..=2 {
                g.ellipse(
                    x + i as f32 * 2.0,
                    y - 2.2 + (i & 1) as f32 * 0.4,
                    1.5,
                    1.6,
                    3,
                    (170 + i * 15) as u8,
                );
            }
            for i in -2..=2 {
                let f = i as f32;
                g.clip(|g| {
                    g.line(
                        [x + f * 2.0 - 0.6, y - 3.0],
                        [x + f * 2.0 + 0.4, y - 1.0],
                        0.5,
                        3,
                        245,
                    )
                });
            }
        } else {
            g.poly(
                &[
                    [x - rx + 1.0, y - 3.0],
                    [x + rx - 1.0, y - 3.0],
                    [x + rx - 1.0, y - 1.0],
                    [x + 1.0, y - 1.7],
                    [x, y - 0.6],
                    [x - 1.0, y - 1.5],
                    [x - rx + 1.0, y - 1.0],
                ],
                3,
                150,
            );
            for i in -2..=2 {
                let f = i as f32;
                g.clip(|g| {
                    g.line(
                        [x + f * 2.0, y - 3.0],
                        [x + f * 2.0 + 0.3, y - 1.0],
                        0.5,
                        3,
                        235,
                    )
                });
            }
        }
    }
}
