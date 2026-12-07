//! Articulated hand and foot silhouette rasterization.

use super::Region;
use crate::render::character::rig::{MaskCanvas, Pose};

pub(super) fn draw_hand(i: usize, k: f32, r: &Region, g: &mut MaskCanvas<'_>) {
    let [x, y] = r.center;
    let (dx, dy) = (x - r.from[0], y - r.from[1]);
    let len = dx.hypot(dy).max(1.0);
    let (vx, vy, ux, uy) = (dx / len, dy / len, -dy / len, dx / len);
    let pt = |a: f32, b: f32| [x + ux * a + vx * b, y + uy * a + vy * b];
    let w = r.width * k;
    g.poly(
        &[
            pt(-w, -1.3),
            pt(w, -1.3),
            pt(w * 0.85, 1.2),
            pt(-w * 0.85, 1.2),
        ],
        1,
        210,
    );
    let cnt = if i == 9 { 3 } else { 4 };
    for j in 0..cnt {
        let a = (j as f32 - (cnt - 1) as f32 * 0.5) * w * 0.5;
        let fl = match i {
            3 => 2.6,
            6 => 1.0,
            8 => 2.5,
            _ => 1.8 - (j as f32 - 1.5).abs() * 0.2,
        };
        g.line(
            pt(a, 0.6),
            pt(a, fl),
            if i == 0 { 0.5 } else { 0.65 },
            1,
            if j % 2 == 1 { 180 } else { 240 },
        );
        if i == 8 {
            g.poly(
                &[
                    pt(a - 0.25, fl - 0.2),
                    pt(a + 0.25, fl - 0.2),
                    pt(a, fl + 0.8),
                ],
                11,
                225,
            );
        }
    }
    g.line(
        pt(r.handed * w * 0.6, -0.1),
        pt(r.handed * (w + 1.0), 0.9),
        1.0,
        1,
        230,
    );
    if i == 9 {
        g.poly(
            &[pt(-w, 0.0), pt(w, 0.0), pt(w * 0.7, 2.0), pt(-w * 0.7, 2.0)],
            1,
            170,
        );
    }
    g.clip(|g| g.line(pt(-w * 0.4, -1.0), pt(-w * 0.4, 0.8), 0.5, 1, 250));
}

pub(super) fn draw_foot(i: usize, k: f32, p: &Pose, r: &Region, g: &mut MaskCanvas<'_>) {
    let [x, y] = r.center;
    g.line([x, y - 2.5], [x, y], 2.8 * k, 1, 195);
    g.ellipse(
        x,
        y,
        if p.axial_rest { 2.1 } else { 3.0 } * k,
        if p.axial_rest { 2.9 } else { 1.7 },
        1,
        205,
    );
    g.clip(|g| {
        g.ellipse(
            x - 0.7,
            y - 0.6,
            if p.axial_rest { 1.3 } else { 2.1 } * k,
            if p.axial_rest { 1.8 } else { 0.8 },
            1,
            245,
        )
    });
    for j in 0..4 {
        let tx = x + (j as f32 - 1.5) * if p.axial_rest { 0.85 } else { 1.1 } * k;
        g.line(
            [tx, y + if p.axial_rest { 1.5 } else { 0.5 }],
            [tx, y + if p.axial_rest { 2.4 } else { 1.3 }],
            0.45,
            1,
            130,
        );
        if i == 8 {
            g.poly(
                &[[tx - 0.3, y + 1.0], [tx + 0.3, y + 1.0], [tx, y + 2.0]],
                11,
                220,
            );
        }
    }
    if i == 7 {
        g.clip(|g| g.line([x, y - 1.0], [x, y + 1.8], 0.7, 9, 180));
    }
    if i == 9 {
        g.poly(
            &[
                [x - 3.0 * k, y],
                [x - 2.5 * k, y + 1.8],
                [x + 2.5 * k, y + 1.8],
                [x + 3.0 * k, y],
            ],
            1,
            170,
        );
    }
}
