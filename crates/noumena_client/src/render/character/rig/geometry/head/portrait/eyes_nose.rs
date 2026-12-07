//! Default portrait eye and nose rendering (including muzzle/snout races).

use super::super::HeadCanvas;
use crate::render::character::catalog::{ActionState, CharacterSpec, parts::RenderOptions};
use crate::render::character::rig::Pose;

pub(super) fn draw_eyes(
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    eye_style: &str,
    g: &mut HeadCanvas<'_, '_>,
) {
    let (x, y, side, sign, sleeping) = (p.x, p.head_y, p.side, p.sign, p.sleeping);
    g.use_part("eyes", spec, opts);
    let closed = sleeping
        || (matches!(
            p.state,
            ActionState::Idle | ActionState::Sitting | ActionState::Reading
        ) && (4.7..4.88).contains(&p.phase));
    let focused = matches!(
        p.state,
        ActionState::Attacking | ActionState::Casting | ActionState::Reading
    );
    let front_sides: &[f32] = if side { &[sign] } else { &[-1.0, 1.0] };
    for &s in front_sides {
        let ex = x + s * if side { 2.7 } else { 2.65 };
        let ey = y + 1.4;
        if closed {
            g.line([ex - 1.4, ey], [ex, ey + 0.35], 0.55, 9, 220);
            g.line([ex, ey + 0.35], [ex + 1.2, ey], 0.55, 9, 220);
            continue;
        }
        g.ellipse(ex, ey, 1.65, if focused { 0.7 } else { 1.0 }, 9, 235);
        g.ellipse(
            ex,
            ey + 0.13,
            1.3,
            if focused { 0.5 } else { 0.7 },
            if eye_style == "glow" { 6 } else { 8 },
            245,
        );
        let gaze = if side { sign * 0.3 } else { 0.0 };
        g.ellipse(
            ex + gaze,
            ey + 0.12,
            0.72,
            if focused { 0.6 } else { 0.85 },
            if eye_style == "glow" { 6 } else { 5 },
            250,
        );
        g.ellipse(
            ex + gaze,
            ey + 0.1,
            if eye_style == "slit" { 0.23 } else { 0.36 },
            0.64,
            9,
            245,
        );
        g.ellipse(ex + gaze - 0.28, ey - 0.24, 0.27, 0.27, 8, 255);
        g.line([ex - 1.5, ey - 0.65], [ex + 1.3, ey - 0.65], 0.45, 9, 220);
    }
}

pub(super) fn draw_nose(
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    nose_style: &str,
    g: &mut HeadCanvas<'_, '_>,
) {
    let preset = spec.preset();
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    g.use_part("nose", spec, opts);
    let muzzle = opts.traits && matches!(preset.feature, "muzzle" | "crest" | "horns");
    let nx = x + if side { sign * 5.0 } else { 0.0 };
    let broad = nose_style == "broad";
    let button = nose_style == "button";
    if muzzle {
        g.ellipse(nx, y + 4.7, if side { 3.2 } else { 3.0 }, 1.8, 1, 235);
        g.clip(|g| {
            g.ellipse(
                nx + if side { sign } else { 0.0 },
                y + 5.2,
                2.0,
                1.1,
                1,
                165,
            )
        });
    }
    if side {
        g.poly(
            &[
                [x + sign * 3.6, y + 1.6],
                [nx + sign * if button { 1.5 } else { 1.0 }, y + 3.8],
                [nx + sign * 0.3, y + 5.1],
                [x + sign * 3.4, y + 4.2],
            ],
            1,
            235,
        );
        g.line([nx, y + 4.4], [nx + sign * 0.8, y + 4.4], 0.5, 9, 150);
        g.line(
            [nx - sign * 0.4, y + 2.8],
            [nx + sign * 0.6, y + 3.7],
            0.5,
            1,
            255,
        );
    } else {
        g.ellipse(
            nx,
            y + 3.8,
            if broad {
                1.9
            } else if button {
                1.5
            } else {
                1.0
            },
            if button { 1.35 } else { 1.0 },
            1,
            170,
        );
        g.ellipse(
            nx - 0.35,
            y + 3.2,
            if broad { 1.1 } else { 0.65 },
            0.9,
            1,
            255,
        );
        for s in [-1.0_f32, 1.0] {
            g.ellipse(
                nx + s * if broad { 1.2 } else { 0.7 },
                y + 4.25,
                0.3,
                0.22,
                9,
                180,
            );
        }
    }
    if muzzle && preset.feature == "muzzle" {
        g.ellipse(
            nx + if side { sign } else { 0.0 },
            y + 3.7,
            1.1,
            0.65,
            9,
            210,
        );
    }
}
