//! Default portrait mouth, teeth/tusks, beard, moustache, and eyebrow rendering.

use super::super::HeadCanvas;
use crate::render::character::catalog::{ActionState, CharacterSpec, parts::RenderOptions};
use crate::render::character::rig::Pose;

pub(super) fn draw_mouth_and_teeth(
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    g: &mut HeadCanvas<'_, '_>,
) {
    let preset = spec.preset();
    let (x, y, side, sign, sleeping) = (p.x, p.head_y, p.side, p.sign, p.sleeping);
    let front_sides: &[f32] = if side { &[sign] } else { &[-1.0, 1.0] };
    g.use_part("mouth", spec, opts);
    let mx = x + if side { sign * 3.5 } else { 0.0 };
    let my = y + 6.15;
    g.line(
        [mx - 1.65, my - 0.45],
        [mx + 1.65, my - 0.45],
        0.75,
        10,
        205,
    );
    if p.state == ActionState::Eating && p.chewing {
        g.ellipse(mx, my, 1.35, 0.85, 9, 220);
    } else {
        g.poly(
            &[
                [mx - 1.8, my],
                [mx, my + 0.3],
                [mx + 1.8, my],
                [mx + 1.2, my + 0.55],
                [mx - 1.2, my + 0.55],
            ],
            9,
            210,
        );
    }
    g.line([mx - 1.0, my + 0.8], [mx + 1.0, my + 0.8], 0.5, 10, 250);
    g.use_part("teeth", spec, opts);
    if opts.traits && matches!(preset.feature, "tusks" | "small-tusks") {
        for &s in front_sides {
            let tx = x + s * if side { 4.5 } else { 3.2 };
            let tip = y + if preset.feature == "tusks" { 2.5 } else { 4.7 };
            g.poly(
                &[
                    [tx - 1.0, y + 7.0],
                    [tx + 0.8, y + 7.0],
                    [tx + s * 0.6, tip],
                ],
                11,
                155,
            );
            g.clip(|g| g.line([tx, y + 6.5], [tx + s * 0.5, tip + 0.6], 0.65, 11, 255));
        }
    } else if !sleeping {
        let scale = opts.resolution as f32 / 64.0;
        let ty = ((my * scale).floor() + 0.5) / scale;
        for s in [-1.0_f32, 1.0] {
            g.line([mx + s * 0.18, ty], [mx + s * 0.85, ty], 0.45, 11, 245);
        }
    }
}

pub(super) fn draw_beard_moustache_brows(
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    g: &mut HeadCanvas<'_, '_>,
) {
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    g.use_part("beard", spec, opts);
    g.poly(
        &[
            [x - 4.8, y + 5.6],
            [x - 2.0, y + 7.0],
            [x + 2.0, y + 7.0],
            [x + 4.8, y + 5.6],
            [x + 4.0, y + 10.0],
            [x + 1.5, y + 14.5],
            [x - 1.0, y + 14.0],
            [x - 4.0, y + 10.0],
        ],
        3,
        135,
    );
    g.clip(|g| g.ellipse(x - 0.8, y + 9.5, 3.0, 4.0, 3, 210));
    g.use_part("moustache", spec, opts);
    for s in [-1.0_f32, 1.0] {
        g.poly(
            &[
                [x + s * 0.2, y + 4.9],
                [x + s * 1.8, y + 4.8],
                [x + s * 3.7, y + 6.2],
                [x + s * 2.6, y + 6.4],
                [x + s * 0.3, y + 5.8],
            ],
            3,
            130,
        );
    }
    g.use_part("eyebrows", spec, opts);
    let front_sides: &[f32] = if side { &[sign] } else { &[-1.0, 1.0] };
    for &s in front_sides {
        g.line(
            [x + s * 1.4, y - 0.15],
            [x + s * 3.7, y - 0.65],
            0.75,
            3,
            120,
        );
    }
}
