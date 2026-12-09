//! Held action props and spell effects (weapons, tools, books, meals, casting orbs).

use super::{Pose, actions::PropLayer};
use crate::render::character::catalog::ActionState;
use crate::render::character::rig::MaskCanvas;
use std::f32::consts::TAU;

pub fn props(
    p: &Pose,
    left_hand: [f32; 2],
    right_hand: [f32; 2],
    g: &mut MaskCanvas<'_>,
    layer: PropLayer,
) {
    let f = p.forward;
    g.use_part("held_item");
    if matches!(p.state, ActionState::Attacking | ActionState::Mining) {
        let atk = p.state == ActionState::Attacking;
        let angle = -1.2 + 2.0 * p.pulse;
        let len = if atk { 13.0 } else { 11.0 } * p.h.clamp(0.65, 1.0);
        let tip = [
            right_hand[0] + f * angle.cos() * len,
            right_hand[1] + angle.sin() * len,
        ];
        let norm = [-f * angle.sin(), angle.cos()];
        g.line(
            right_hand,
            tip,
            if atk { 2.8 } else { 2.0 },
            if atk { 4 } else { 7 },
            220,
        );
        let center = if atk {
            [
                right_hand[0] + (tip[0] - right_hand[0]) * 0.15,
                right_hand[1] + (tip[1] - right_hand[1]) * 0.15,
            ]
        } else {
            tip
        };
        let span = if atk { 3.0 } else { 5.0 };
        g.line(
            [center[0] - norm[0] * span, center[1] - norm[1] * span],
            [center[0] + norm[0] * span, center[1] + norm[1] * span],
            2.0,
            4,
            220,
        );
    }
    if p.state == ActionState::Farming {
        let tip = [p.x + f * (15.0 - 3.0 * p.pulse), 56.0];
        g.line(right_hand, tip, 2.0, 7, 220);
        g.line(tip, [tip[0] + f * 5.0, 55.0], 3.0, 4, 220);
        g.use_part("action_effect");
        g.line([p.x + f * 21.0, 58.0], [p.x + f * 21.0, 52.0], 1.5, 2, 220);
        g.ellipse(p.x + f * 19.0, 53.0, 2.0, 1.0, 2, 220);
        g.ellipse(p.x + f * 23.0, 54.0, 2.0, 1.0, 2, 220);
    }
    if p.state == ActionState::Reading && layer != PropLayer::Food {
        let [cx, cy] = p.book_center;
        let w = p.book_half_w;
        g.poly(
            &[
                [cx - w - 0.5, cy - 3.0],
                [cx, cy - 1.5],
                [cx + w + 0.5, cy - 3.0],
                [cx + w + 0.5, cy + 3.0],
                [cx, cy + 4.2],
                [cx - w - 0.5, cy + 3.0],
            ],
            13,
            180,
        );
        for s in [-1.0_f32, 1.0] {
            g.poly(
                &[
                    [cx + s * 0.3, cy - 1.5],
                    [cx + s * w, cy - 2.6],
                    [cx + s * w, cy + 2.4],
                    [cx + s * 0.3, cy + 3.5],
                ],
                8,
                235,
            );
            for j in 0..3 {
                let jf = j as f32;
                g.line(
                    [cx + s * 0.8, cy - 0.3 + jf],
                    [cx + s * (w - 0.6), cy - 1.0 + jf],
                    0.35,
                    9,
                    170,
                );
            }
        }
        g.line([cx, cy - 1.4], [cx, cy + 3.6], 0.55, 7, 220);
        if p.page_lift > 0.02 {
            let edge = cx + w * (1.0 - 2.0 * p.page_turn);
            g.poly(
                &[
                    [cx, cy - 1.5],
                    [edge, cy - 2.7 - p.page_lift],
                    [edge, cy + 2.0 - p.page_lift],
                    [cx, cy + 3.5],
                ],
                8,
                255,
            );
        }
    }
    if p.state == ActionState::Eating {
        if layer != PropLayer::Food {
            let o = left_hand;
            g.poly(
                &[
                    [o[0] - 3.4, o[1] - 1.0],
                    [o[0] + 3.4, o[1] - 1.0],
                    [o[0] + 2.2, o[1] + 1.5],
                    [o[0] - 2.2, o[1] + 1.5],
                ],
                4,
                175,
            );
            g.ellipse(o[0], o[1] - 1.0, 3.4, 1.0, 4, 245);
            g.ellipse(o[0], o[1] - 1.1, 2.6, 0.55, 7, 160);
        }
        if layer != PropLayer::Support {
            let ef = if p.side { p.sign } else { 1.0 };
            g.ellipse(
                right_hand[0] + ef * 1.4,
                right_hand[1] - 0.6,
                1.25 * p.food_size,
                1.1 * p.food_size,
                4,
                235,
            );
            g.line(
                right_hand,
                [right_hand[0] + ef, right_hand[1] - 0.5],
                0.6,
                7,
                220,
            );
        }
    }
    if p.state == ActionState::Casting {
        g.use_part("action_effect");
        for h in [right_hand, left_hand] {
            g.ellipse(h[0], h[1] - 3.0, 2.0 + p.pulse, 2.0 + p.pulse, 6, 255);
            for i in 0..3 {
                let a = p.phase + (i as f32) * TAU / 3.0;
                g.ellipse(
                    h[0] + a.cos() * 5.0,
                    h[1] - 3.0 + a.sin() * 5.0,
                    0.7,
                    0.7,
                    6,
                    255,
                );
            }
        }
    }
}
