//! Nose shape override variants (12 designs).

use super::super::super::HeadCanvas;
use crate::render::character::catalog::Direction;
use crate::render::character::rig::Pose;

pub(super) fn draw(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    if p.direction == Direction::North {
        return;
    }
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let front_sides: &[f32] = if side { &[sign] } else { &[-1.0, 1.0] };
    const NW: [f32; 12] = [1.0, 1.4, 2.1, 1.0, 1.15, 1.3, 1.1, 1.65, 1.8, 1.5, 1.3, 2.4];
    const NL: [f32; 12] = [2.0, 1.5, 2.1, 3.3, 1.1, 2.9, 1.7, 2.0, 1.1, 2.8, 1.8, 2.2];
    let (nx, w, l) = (x + if side { sign * 4.8 } else { 0.0 }, NW[i], NL[i]);
    if side {
        g.poly(
            &[
                [nx - sign * 1.3, y + 1.2],
                [nx + sign * if i == 5 { 1.6 } else { 0.4 }, y + 2.5],
                [nx + sign * if i == 3 { 2.0 } else { w * 0.7 }, y + 2.0 + l],
                [nx - sign * 0.6, y + 4.8],
            ],
            1,
            180,
        );
        g.clip(|g| {
            g.line(
                [nx - sign * 0.4, y + 2.0],
                [nx + sign * 0.4, y + 2.0 + l],
                0.6,
                1,
                255,
            )
        });
    } else {
        g.poly(
            &[
                [nx - 0.7, y + 1.6],
                [nx + 0.7, y + 1.6],
                [nx + w, y + 2.0 + l],
                [nx, y + 3.0 + l],
                [nx - w, y + 2.0 + l],
            ],
            1,
            160,
        );
        g.ellipse(nx - 0.3, y + 2.4, w * 0.5, l * 0.5, 1, 250);
    }
    if i == 10 {
        g.poly(
            &[[nx - w, y + 3.4], [nx + w, y + 3.4], [nx, y + 4.7]],
            9,
            220,
        );
        g.line([nx, y + 4.5], [nx, y + 5.5], 0.5, 9, 220);
    } else if i == 11 {
        for s in [-1.0_f32, 1.0] {
            g.line(
                [nx + s * 1.3, y + 3.0],
                [nx + s * 0.9, y + 4.4],
                0.55,
                9,
                220,
            );
        }
    } else {
        for &s in front_sides {
            g.ellipse(nx + s * w * 0.6, y + 2.6 + l, 0.28, 0.23, 9, 180);
        }
    }
    if i == 6 {
        g.line([nx - 0.5, y + 4.0], [nx + 0.5, y + 3.7], 0.6, 1, 255);
    }
    if i == 9 {
        g.line([nx - w, y + 3.0], [nx, y + 4.9], 0.55, 1, 120);
    }
}
