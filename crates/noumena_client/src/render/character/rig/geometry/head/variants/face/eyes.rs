//! Eye shape override variants (12 designs).

use super::super::super::HeadCanvas;
use crate::render::character::catalog::{ActionState, Direction};
use crate::render::character::rig::Pose;

pub(super) fn draw(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    if p.direction == Direction::North {
        return;
    }
    let (x, y, side, sign, sleeping) = (p.x, p.head_y, p.side, p.sign, p.sleeping);
    let front_sides: &[f32] = if side { &[sign] } else { &[-1.0, 1.0] };
    const W: [f32; 12] = [
        1.4, 1.7, 1.95, 1.65, 1.7, 1.7, 1.6, 1.3, 1.05, 1.55, 1.5, 1.65,
    ];
    const H: [f32; 12] = [
        1.1, 0.8, 0.95, 0.45, 0.8, 0.8, 0.9, 0.7, 0.65, 0.95, 0.85, 0.8,
    ];
    let blink = sleeping
        || (matches!(
            p.state,
            ActionState::Idle | ActionState::Sitting | ActionState::Reading
        ) && (4.7..4.88).contains(&p.phase));
    for &s in front_sides {
        let cx = x + s * if i == 8 { 2.9 } else { 2.65 };
        let cy = y + 1.4;
        let tilt = match i {
            4 => -0.5,
            5 => 0.5,
            11 => -0.2,
            _ => 0.0,
        };
        let (w, h) = (W[i], H[i]);
        if blink {
            g.line([cx - w, cy], [cx, cy + 0.3], 0.55, 9, 220);
            g.line([cx, cy + 0.3], [cx + w, cy], 0.55, 9, 220);
            continue;
        }
        if i == 7 {
            g.ellipse(cx, cy, 1.8, 1.3, 1, 120);
        }
        if i == 11 {
            g.poly(
                &[
                    [cx - w, cy],
                    [cx - w * 0.6, cy - h],
                    [cx + w, cy - h * 0.5],
                    [cx + w, cy + h],
                    [cx - w * 0.5, cy + h],
                ],
                9,
                220,
            );
        } else {
            g.ellipse(cx, cy, w, h, 9, 220);
        }
        g.poly(
            &[
                [cx - w + 0.25, cy],
                [cx - w * 0.45, cy - h + 0.25],
                [cx + w - 0.2, cy + tilt - h * 0.3],
                [cx + w - 0.3, cy + tilt + h * 0.7],
                [cx - w * 0.5, cy + h - 0.15],
            ],
            if i == 10 { 6 } else { 8 },
            245,
        );
        let gaze = if side { sign * 0.3 } else { 0.0 };
        g.ellipse(
            cx + gaze,
            cy + 0.1,
            if i == 8 { 0.45 } else { 0.7 },
            h * 0.8,
            if i == 10 { 6 } else { 5 },
            250,
        );
        g.ellipse(
            cx + gaze,
            cy + 0.1,
            if i == 9 { 0.19 } else { 0.32 },
            h * 0.7,
            9,
            255,
        );
        g.ellipse(cx + gaze - 0.25, cy - 0.2, 0.25, 0.25, 8, 255);
        g.line(
            [cx - w, cy - h * 0.7],
            [cx + w, cy + tilt - h * 0.7],
            if i == 6 { 0.9 } else { 0.4 },
            9,
            230,
        );
    }
}
