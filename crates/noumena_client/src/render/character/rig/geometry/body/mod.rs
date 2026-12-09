//! Articulated body region layout and 12 anatomical profiles ported from `body-geometry.js`.

mod extremities;
mod layout;
mod trunk;

pub use layout::{BodyRegions, Region, RegionKind, layout};

use crate::render::character::rig::{MaskCanvas, Pose};

const WIDTHS: [f32; 12] = [
    0.78, 1.0, 1.18, 1.08, 1.12, 1.06, 0.94, 0.9, 1.12, 1.02, 1.06, 1.03,
];

#[must_use]
pub fn region_uv(r: Option<&Region>, bounds: [f32; 4], x: f32, y: f32) -> (f32, f32) {
    if let Some(reg) = r
        && reg.kind == RegionKind::Limb
    {
        let segs = [(reg.a, reg.b), (reg.b, reg.c)];
        let l0 = (reg.b[0] - reg.a[0]).hypot(reg.b[1] - reg.a[1]).max(1.0);
        let l1 = (reg.c[0] - reg.b[0]).hypot(reg.c[1] - reg.b[1]).max(1.0);
        let total = l0 + l1;
        let mut best = (f32::MAX, 0.5_f32, 0.5_f32);
        for (idx, (a, b)) in segs.into_iter().enumerate() {
            let len = if idx == 0 { l0 } else { l1 };
            let dx = (b[0] - a[0]) / len;
            let dy = (b[1] - a[1]) / len;
            let t = ((x - a[0]) * dx + (y - a[1]) * dy).clamp(0.0, len);
            let cx = a[0] + dx * t;
            let cy = a[1] + dy * t;
            let dist = (x - cx).hypot(y - cy);
            if dist < best.0 {
                let u = 0.5 + ((x - cx) * -dy + (y - cy) * dx) / (reg.width * 1.25);
                let v = (if idx == 1 { l0 } else { 0.0 } + t) / total;
                best = (dist, u, v);
            }
        }
        return (best.1, best.2);
    }
    (
        (x - bounds[0]) / (bounds[2] - bounds[0]).max(0.5),
        (y - bounds[1]) / (bounds[3] - bounds[1]).max(0.5),
    )
}

pub fn shape(
    part: &str,
    index: Option<usize>,
    p: &Pose,
    r: &Region,
    seg: Option<&str>,
    g: &mut MaskCanvas<'_>,
) {
    let i = index.unwrap_or(1).min(11);
    let k = WIDTHS[i];
    match r.kind {
        RegionKind::Torso => trunk::draw_torso(part, k, r, g),
        RegionKind::Neck | RegionKind::Shoulder => trunk::draw_neck_or_shoulder(i, k, r, g),
        RegionKind::Limb => trunk::draw_limb(i, k, r, seg, g),
        RegionKind::Hand => extremities::draw_hand(i, k, r, g),
        RegionKind::Foot => extremities::draw_foot(i, k, p, r, g),
    }
    draw_profile_accents(i, r.center, g);
}

fn draw_profile_accents(i: usize, [cx, cy]: [f32; 2], g: &mut MaskCanvas<'_>) {
    match i {
        2 => g.clip(|g| g.line([cx - 1.5, cy], [cx + 1.5, cy], 0.6, 1, 150)),
        4 => g.clip(|g| g.line([cx - 2.0, cy + 1.0], [cx + 2.0, cy + 1.0], 0.8, 1, 140)),
        5 => g.clip(|g| g.ellipse(cx - 0.4, cy + 0.5, 2.0, 1.2, 1, 230)),
        6 => g.clip(|g| {
            g.poly(
                &[[cx - 2.0, cy - 2.0], [cx + 2.0, cy], [cx, cy + 2.0]],
                1,
                130,
            )
        }),
        7 => {
            for j in -1..=1 {
                g.clip(|g| {
                    g.line(
                        [cx + j as f32, cy - 3.0],
                        [cx + j as f32 + 0.5, cy + 3.0],
                        0.4,
                        1,
                        if j == 0 { 250 } else { 125 },
                    )
                });
            }
        }
        8 => {
            for j in -1..=1 {
                let jf = j as f32 * 1.4;
                g.clip(|g| {
                    g.poly(
                        &[
                            [cx - 2.0, cy + jf],
                            [cx, cy + jf - 1.0],
                            [cx + 2.0, cy + jf],
                            [cx, cy + jf + 1.0],
                        ],
                        1,
                        if j % 2 != 0 { 160 } else { 235 },
                    )
                });
            }
        }
        9 => {
            for a in -2..=2 {
                for b in -2..=2 {
                    g.clip(|g| {
                        g.ellipse(
                            cx + a as f32 * 1.2 + (b & 1) as f32 * 0.5,
                            cy + b as f32 * 1.2,
                            0.48,
                            0.3,
                            1,
                            125,
                        )
                    });
                }
            }
        }
        10 => {
            for j in -3..=3 {
                g.clip(|g| {
                    g.line(
                        [cx + j as f32 * 0.6, cy - 2.0],
                        [cx + j as f32 * 0.6 + 0.6, cy + 2.0],
                        0.45,
                        1,
                        if j % 2 != 0 { 130 } else { 245 },
                    )
                });
            }
        }
        11 => g.clip(|g| {
            g.poly(
                &[
                    [cx - 2.0, cy],
                    [cx, cy - 3.0],
                    [cx + 2.0, cy + 1.0],
                    [cx, cy + 3.0],
                ],
                1,
                145,
            );
            g.line([cx, cy - 3.0], [cx + 0.5, cy + 2.0], 0.65, 4, 245);
        }),
        _ => {}
    }
}
