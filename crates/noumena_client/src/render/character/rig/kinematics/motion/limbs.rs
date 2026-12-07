//! Leg and arm articulated motion curves for gait, sitting, sleeping, swimming, reading, and eating.

use super::{bend, gait, smooth};
use crate::render::character::catalog::ActionState;
use crate::render::character::rig::Pose;
use std::f32::consts::TAU;

pub fn leg_motion(p: &Pose, s: f32, hip: [f32; 2], knee: &mut [f32; 2], foot: &mut [f32; 2]) {
    if matches!(p.state, ActionState::Walk | ActionState::Running) {
        let g = gait(p, s);
        *foot = [
            hip[0]
                + if p.side {
                    p.sign * g.offset
                } else {
                    s * 0.35 * p.phase.sin()
                },
            58.0 - g.lift,
        ];
        *knee = if p.side {
            bend(hip, *foot, 8.1 * p.h, p.sign)
        } else {
            [
                (hip[0] + foot[0]) * 0.5 + s * 0.45,
                (hip[1] + foot[1]) * 0.5 - g.lift * 0.3,
            ]
        };
    }
    if p.state == ActionState::Sitting {
        *knee = [
            hip[0] + if p.side { p.sign * 6.0 * p.h } else { s * 0.8 },
            p.hip_y + 0.8 * p.h,
        ];
        *foot = [
            knee[0] + if p.side { p.sign * 0.5 * p.h } else { 0.0 },
            58.0,
        ];
    }
    if p.axial_rest && p.state == ActionState::Swimming {
        let kick = p.pulse;
        *foot = [
            hip[0] + s * (0.6 + 3.0 * kick) * p.h,
            56.0 - 3.0 * kick * p.h,
        ];
        *knee = [
            hip[0] + s * (1.0 + 2.2 * kick) * p.h,
            (p.hip_y + foot[1]) * 0.5 - 0.5 * kick * p.h,
        ];
    }
    if p.state == ActionState::Sleep {
        let dir_s = if p.side { p.sign } else { 1.0 };
        *foot = [hip[0] + s * 0.6 * dir_s, 56.5 + s * 0.35];
        let k_s = if p.axial_rest { s * 0.5 } else { dir_s };
        *knee = [
            hip[0] + k_s * 2.3 * p.h,
            (p.hip_y + foot[1]) * 0.5 - 0.5 * p.h,
        ];
    }
}

pub fn arm_motion(
    p: &Pose,
    s: f32,
    shoulder: [f32; 2],
    knee: [f32; 2],
    hand: &mut [f32; 2],
    elbow: &mut [f32; 2],
    primary: bool,
) {
    let (h, x, y, hip_y) = (p.h, p.x, p.head_y, p.hip_y);
    match p.state {
        ActionState::Walk | ActionState::Running => {
            let run = p.state == ActionState::Running;
            let g = gait(p, s);
            *hand = [
                shoulder[0]
                    - if p.side {
                        p.sign * g.offset * 0.8
                    } else {
                        s * p.phase.sin() * 0.6
                    },
                hip_y - if run { 4.5 } else { 1.5 } * h
                    + if run {
                        s * p.phase.sin() * 1.5 * h
                    } else {
                        0.0
                    },
            ];
        }
        ActionState::Sitting => {
            *hand = [
                knee[0] - if p.side { p.sign } else { s } * 0.7,
                knee[1] - 1.7,
            ]
        }
        ActionState::Sleep => {
            let f = if p.side { p.sign } else { 1.0 };
            *hand = match (p.axial_rest, primary) {
                (true, true) => [x + s * 4.0, y + 9.8],
                (true, false) => [x + s * 2.0, hip_y - 3.0],
                (false, true) => [x - f * 3.4, y + 9.6],
                (false, false) => [x + f * 1.6, hip_y - 3.0],
            };
        }
        ActionState::Swimming if p.axial_rest => {
            let (u, reach_y, reach_x, wide, fold, bottom) = (
                p.phase / TAU,
                (y + 4.0 - 6.0 * h).max(5.0),
                (p.shoulders * 0.72).max(6.8),
                p.shoulders + 5.0 * h,
                (p.shoulders * 0.55).max(4.0),
                shoulder[1] + 6.0 * h,
            );
            let (dx, dy) = if (0.2..0.55).contains(&u) {
                let t = smooth((u - 0.2) / 0.35);
                (
                    reach_x + (wide - reach_x) * t,
                    reach_y + (bottom - reach_y) * t,
                )
            } else if (0.55..0.8).contains(&u) {
                let t = smooth((u - 0.55) / 0.25);
                (wide + (fold - wide) * t, bottom - 2.0 * h * t)
            } else if u >= 0.8 {
                let t = smooth((u - 0.8) / 0.2);
                (
                    fold + (reach_x - fold) * t,
                    bottom - 2.0 * h + (reach_y - bottom + 2.0 * h) * t,
                )
            } else {
                (reach_x, reach_y)
            };
            *hand = [x + s * dx, dy];
        }
        ActionState::Reading => {
            let turn = if primary { 0.0 } else { p.page_lift };
            *hand = [
                p.book_center[0] + s * p.book_half_w * (1.0 - turn * 0.65),
                p.book_center[1] + 2.0 - turn * 1.8,
            ];
        }
        ActionState::Eating => {
            let f = if p.side { p.sign } else { 1.0 };
            let bowl = [
                x + if p.side { p.sign * 6.0 } else { 4.0 },
                (y + 17.0).max(hip_y - 2.0),
            ];
            *hand = if primary {
                let (rest, tgt) = (
                    [bowl[0] - f * 2.0, bowl[1] - 2.0],
                    [p.mouth[0] - f * 1.4, p.mouth[1] + 0.6],
                );
                [
                    rest[0] + (tgt[0] - rest[0]) * p.bite,
                    rest[1] + (tgt[1] - rest[1]) * p.bite,
                ]
            } else {
                bowl
            };
        }
        _ => {}
    }
    let bend_s = if p.side {
        -p.sign
    } else if p.axial_rest && p.state == ActionState::Swimming {
        -s
    } else {
        s
    };
    *elbow = bend(shoulder, *hand, (6.2 * h).max(3.5), bend_s);
}
