//! Torso, neck, shoulder, and articulated limb segment rasterization.

use super::Region;
use crate::render::character::rig::MaskCanvas;

pub(super) fn draw_torso(part: &str, k: f32, r: &Region, g: &mut MaskCanvas<'_>) {
    let (a, b, top, bot, x) = (r.top_w * k, r.bot_w * k, r.top, r.bottom, r.cx);
    g.poly(
        &[[x - a, top], [x + a, top], [x + b, bot], [x - b, bot]],
        1,
        205,
    );
    g.clip(|g| {
        g.poly(
            &[
                [x + a * 0.4, top],
                [x + a, top],
                [x + b, bot],
                [x + b * 0.2, bot],
            ],
            1,
            135,
        )
    });
    g.clip(|g| {
        g.ellipse(
            x - a * 0.25,
            (top + bot) * 0.5,
            a * 0.55,
            ((bot - top) * 0.5).max(0.6),
            1,
            238,
        )
    });
    if part == "chest" {
        for s in [-1.0_f32, 1.0] {
            g.clip(|g| {
                g.line(
                    [x + s * 0.8, top + 2.0],
                    [x + s * a * 0.75, top + 1.5],
                    0.6,
                    1,
                    250,
                )
            });
        }
        g.clip(|g| g.line([x, top + 2.0], [x, bot - 0.5], 0.5, 1, 150));
    } else if part == "upper_back" {
        for s in [-1.0_f32, 1.0] {
            g.clip(|g| {
                g.line(
                    [x + s * a * 0.7, top + 1.0],
                    [x + s * 2.0, bot - 1.0],
                    0.6,
                    1,
                    145,
                )
            });
        }
        g.clip(|g| g.line([x - 0.5, top], [x - 0.5, bot], 0.6, 1, 250));
    } else {
        g.clip(|g| g.line([x - 1.0, top], [x - 0.8, bot], 0.6, 1, 250));
        g.clip(|g| g.line([x + 1.3, top + 0.5], [x + 1.0, bot - 0.5], 0.55, 1, 145));
    }
}

pub(super) fn draw_neck_or_shoulder(i: usize, k: f32, r: &Region, g: &mut MaskCanvas<'_>) {
    let [x, y] = r.center;
    g.ellipse(
        x,
        y,
        r.width * k,
        r.height
            * if i == 3 {
                1.08
            } else if i == 4 {
                0.85
            } else {
                1.0
            },
        1,
        195,
    );
    g.clip(|g| g.ellipse(x - 0.7, y - 0.5, r.width * k * 0.6, r.height * 0.8, 1, 245));
    g.clip(|g| {
        g.line(
            [x + r.width * 0.5, y - r.height * 0.4],
            [x + r.width * 0.45, y + r.height * 0.7],
            0.55,
            1,
            125,
        )
    });
}

pub(super) fn draw_limb(i: usize, k: f32, r: &Region, seg: Option<&str>, g: &mut MaskCanvas<'_>) {
    let draw_seg = |g: &mut MaskCanvas<'_>, a: [f32; 2], b: [f32; 2], w: f32| {
        g.line(a, b, w, 1, 195);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy).max(1.0);
        let (ux, uy) = (-dy / len, dx / len);
        g.clip(|g| {
            g.line(
                [a[0] + ux * w * 0.24, a[1] + uy * w * 0.24],
                [b[0] + ux * w * 0.2, b[1] + uy * w * 0.2],
                w * 0.28,
                1,
                245,
            )
        });
        g.clip(|g| {
            g.line(
                [a[0] - ux * w * 0.3, a[1] - uy * w * 0.3],
                [b[0] - ux * w * 0.25, b[1] - uy * w * 0.25],
                0.65,
                1,
                130,
            )
        });
    };
    if seg != Some("lower") {
        draw_seg(g, r.a, r.b, r.width * k);
    }
    if seg != Some("upper") {
        draw_seg(g, r.b, r.c, r.width * k * 0.76);
    }
    g.ellipse(
        r.b[0],
        r.b[1],
        r.width * k * 0.38,
        r.width * k * 0.33,
        1,
        185,
    );
    if i == 3 {
        g.clip(|g| {
            g.ellipse(
                (r.a[0] + r.b[0]) * 0.5,
                (r.a[1] + r.b[1]) * 0.5,
                r.width * 0.5,
                r.width * 0.75,
                1,
                235,
            )
        });
    }
}
