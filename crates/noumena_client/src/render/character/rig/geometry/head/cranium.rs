//! Lower cranium, cheek, jaw, and chin polygon shading for front, back, and profile views.

use super::{HeadCanvas, Skull};
use crate::render::character::catalog::Direction;
use crate::render::character::rig::Pose;

pub fn lower(m: &Skull, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    let (x, y, side, sign) = (p.x, p.head_y, p.side, p.sign);
    let dir_s = if side { sign } else { 1.0 };
    let pt = |a: f32, b: f32| [x + dir_s * a, y + b];
    if side {
        g.poly(
            &[
                pt(-m.back, 0.0),
                pt(m.brow, 0.0),
                pt(m.brow + 0.2, 2.9),
                pt(m.projection + 0.6, 5.6),
                pt(m.projection + 0.2, m.depth - 1.0),
                pt(m.projection - 1.0, m.depth),
                pt(0.4, m.depth - 0.1),
                pt(m.hinge, m.corner),
                pt(-m.back + 0.4, 4.0),
            ],
            1,
            210,
        );
        g.clip(|g| {
            g.poly(
                &[
                    pt(-m.back, 0.0),
                    pt(m.ear_x + 0.4, 1.2),
                    pt(m.ear_x + 0.7, 4.8),
                    pt(m.hinge, m.corner),
                    pt(0.4, m.depth - 0.1),
                    pt(-m.back, m.depth),
                ],
                1,
                151,
            );
            g.poly(
                &[
                    pt(m.ear_x + 0.8, 2.3),
                    pt(m.brow - 0.4, 2.1),
                    pt(m.brow - 0.5, 4.4),
                    pt(m.ear_x + 1.5, 5.4),
                ],
                1,
                237,
            );
            g.poly(
                &[
                    pt(m.hinge, m.corner),
                    pt(m.projection + 0.2, m.depth - 1.0),
                    pt(m.projection - 1.0, m.depth),
                    pt(0.4, m.depth - 0.1),
                ],
                1,
                174,
            );
            g.line(
                pt(m.ear_x + 0.8, 4.9),
                pt(m.hinge + 0.5, m.corner),
                0.55,
                1,
                134,
            );
            g.line(
                pt(m.projection - 1.2, m.depth - 1.2),
                pt(m.projection - 0.1, m.depth - 1.3),
                0.55,
                1,
                246,
            );
        });
    } else {
        let back = p.direction == Direction::North;
        let jaw = if back { m.jaw * 0.92 } else { m.jaw };
        let chin = if back { m.chin.max(2.0) } else { m.chin };
        g.poly(
            &[
                pt(-m.temple, 0.0),
                pt(m.temple, 0.0),
                pt(m.cheek, 2.8),
                pt(jaw, m.corner),
                pt(chin, m.depth - 0.35),
                pt(0.0, m.depth),
                pt(-chin, m.depth - 0.35),
                pt(-jaw, m.corner),
                pt(-m.cheek, 2.8),
            ],
            1,
            207,
        );
        g.clip(|g| {
            g.poly(
                &[
                    pt(m.temple * 0.64, 0.0),
                    pt(m.cheek, 2.8),
                    pt(jaw, m.corner),
                    pt(chin, m.depth),
                    pt(chin * 0.4, m.depth - 1.1),
                    pt(m.cheek * 0.6, 4.1),
                ],
                1,
                155,
            );
            g.poly(
                &[
                    pt(-m.temple, 0.0),
                    pt(-m.cheek, 2.8),
                    pt(-jaw, m.corner),
                    pt(-chin, m.depth),
                    pt(-chin * 0.7, m.depth - 1.2),
                    pt(-m.cheek * 0.72, 4.0),
                ],
                1,
                181,
            );
            g.ellipse(
                x - 1.0,
                y + if back { 3.1 } else { 3.7 },
                m.cheek * 0.53,
                if back { 3.2 } else { 1.5 },
                1,
                239,
            );
            if !back {
                for s in [-1.0_f32, 1.0] {
                    g.line(
                        [x + s * m.cheek * 0.6, y + 4.3],
                        [x + s * jaw * 0.79, y + m.corner - 0.4],
                        0.5,
                        1,
                        170,
                    );
                }
                g.ellipse(
                    x - 0.35,
                    y + m.depth - 1.0,
                    (chin * 0.72).max(0.7),
                    0.65,
                    1,
                    241,
                );
                g.line(
                    [x - chin * 0.8, y + m.depth - 0.55],
                    [x + chin * 0.8, y + m.depth - 0.55],
                    0.5,
                    1,
                    168,
                );
            } else {
                g.line([x, y + 5.0], [x, y + m.depth - 1.0], 0.6, 1, 175);
            }
        });
    }
    if m.id == "reptilian" {
        g.clip(|g| {
            for j in 0..3 {
                let jf = j as f32;
                let a = if side {
                    m.projection - 1.5
                } else {
                    -2.0 + jf * 2.0
                };
                let b = if side {
                    m.projection - 0.5
                } else {
                    -1.5 + jf * 2.0
                };
                g.line(pt(a, 5.1), pt(b, 5.8 + jf * 0.3), 0.55, 1, 142);
            }
        });
    }
}
