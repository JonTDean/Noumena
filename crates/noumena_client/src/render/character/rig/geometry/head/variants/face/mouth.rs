//! Mouth and teeth/fang/tusk override variants (12 designs each).

use super::super::super::HeadCanvas;
use crate::render::character::catalog::Direction;
use crate::render::character::rig::Pose;

pub(super) fn draw_mouth(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    if p.direction == Direction::North {
        return;
    }
    let (x, y, side, sign, sleeping) = (p.x, p.head_y, p.side, p.sign, p.sleeping);
    const MW: [f32; 12] = [1.6, 1.8, 2.5, 1.8, 1.5, 2.0, 1.8, 2.0, 1.6, 1.0, 2.7, 2.1];
    const MC: [f32; 12] = [
        0.1, 0.5, 0.7, -0.6, 0.0, 0.2, 0.3, 0.35, 0.0, 0.0, 0.3, -0.15,
    ];
    let (cx, cy, w, c) = (
        x + if side { sign * 3.5 } else { 0.0 },
        y + 6.1,
        MW[i],
        MC[i],
    );
    if !sleeping && (i == 8 || i == 9) {
        g.ellipse(cx, cy, w, if i == 9 { 1.15 } else { 0.8 }, 10, 220);
        g.ellipse(cx, cy, w - 0.35, if i == 9 { 0.8 } else { 0.5 }, 9, 220);
    } else {
        let lw = if i == 5 { 1.1 } else { 0.65 };
        let asym = if i == 7 { 0.6 } else { 0.0 };
        g.line([cx - w, cy - c], [cx, cy], lw, 10, 220);
        g.line([cx, cy], [cx + w, cy - c + asym], lw, 10, 220);
        g.line(
            [cx - w, cy - c + 0.2],
            [cx, cy + 0.3],
            if i == 4 { 0.35 } else { 0.5 },
            9,
            220,
        );
        g.line([cx, cy + 0.3], [cx + w, cy - c + 0.2 + asym], 0.5, 9, 220);
    }
    if i == 6 {
        g.line([cx - 1.0, cy - 0.4], [cx - 0.3, cy - 0.8], 0.5, 10, 250);
        g.line([cx - 0.3, cy - 0.8], [cx + 0.6, cy - 0.3], 0.5, 10, 250);
    }
    if i == 10 {
        g.line([cx, cy - 1.0], [cx, cy + 0.1], 0.5, 9, 220);
    }
    if i != 4 {
        g.line(
            [cx - w * 0.55, cy + 0.9],
            [cx + w * 0.55, cy + 0.9],
            0.45,
            10,
            250,
        );
    }
}

pub(super) fn draw_teeth(i: usize, p: &Pose, g: &mut HeadCanvas<'_, '_>) {
    let (x, y, side, sign, sleeping) = (p.x, p.head_y, p.side, p.sign, p.sleeping);
    if p.direction == Direction::North || (sleeping && i != 8 && i != 9) {
        return;
    }
    let front_sides: &[f32] = if side { &[sign] } else { &[-1.0, 1.0] };
    let (cx, cy) = (x + if side { sign * 3.5 } else { 0.0 }, y + 6.15);
    if (6..=9).contains(&i) {
        const FL: [f32; 4] = [2.3, 1.8, 2.7, 4.5];
        let (len, up) = (FL[i - 6], i >= 8);
        for &s in front_sides {
            let tx = x + s * if side { 4.5 } else { 2.8 };
            let dy = if up { -len } else { len };
            g.poly(
                &[[tx - 0.7, cy], [tx + 0.7, cy], [tx + s * 0.25, cy + dy]],
                11,
                170,
            );
            g.clip(|g| {
                g.line(
                    [tx, cy],
                    [tx + s * 0.2, cy + if up { -len + 0.5 } else { len - 0.5 }],
                    0.5,
                    11,
                    255,
                )
            });
        }
        return;
    }
    const CNT: [usize; 12] = [4, 2, 2, 2, 2, 4, 0, 0, 0, 0, 5, 3];
    const TW: [f32; 12] = [2.7, 1.2, 2.5, 2.4, 1.9, 2.8, 0.0, 0.0, 0.0, 0.0, 3.1, 2.6];
    const TH: [f32; 12] = [
        0.55, 0.45, 0.8, 0.7, 1.5, 1.05, 0.0, 0.0, 0.0, 0.0, 0.9, 1.0,
    ];
    let cnt = CNT[i];
    for j in 0..cnt {
        let tx = cx - TW[i] * 0.5 + (j as f32 + 0.5) * TW[i] / cnt as f32;
        let w = TW[i] / cnt as f32 * 0.8;
        let bot = cy + TH[i] - if i == 11 && j == 1 { 0.65 } else { 0.0 };
        let sh = if i == 3 {
            if j == 0 { -0.3 } else { 0.3 }
        } else {
            0.0
        };
        if i == 5 || i == 10 {
            g.poly(
                &[
                    [tx - w * 0.5, cy - 0.3],
                    [tx + w * 0.5, cy - 0.3],
                    [tx, bot],
                ],
                11,
                if j % 2 == 1 { 205 } else { 250 },
            );
        } else {
            g.poly(
                &[
                    [tx + sh - w * 0.5, cy - 0.25],
                    [tx + sh + w * 0.5, cy - 0.25],
                    [tx + sh + w * 0.5, bot],
                    [tx + sh - w * 0.5, bot],
                ],
                11,
                if j % 2 == 1 { 230 } else { 255 },
            );
        }
    }
}
