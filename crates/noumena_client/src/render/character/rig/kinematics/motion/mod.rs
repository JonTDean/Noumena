//! Articulated contact phases, IK limb bending, and presentation motion curves.

mod limbs;

pub use limbs::{arm_motion, leg_motion};

use super::Pose;
use crate::render::character::catalog::{ActionState, Direction};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
pub struct Gait {
    pub contact: bool,
    pub offset: f32,
    pub lift: f32,
}

#[must_use]
pub fn smooth(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

#[must_use]
pub fn gait(p: &Pose, s: f32) -> Gait {
    let run = p.state == ActionState::Running;
    let u = (p.phase / TAU + if s < 0.0 { 0.5 } else { 0.0 }).rem_euclid(1.0);
    let stance = if run { 0.38 } else { 0.62 };
    let q = (u - stance) / (1.0 - stance);
    let (stride, lift) = (
        if run { 7.0 } else { 4.5 } * p.h,
        if run { 6.0 } else { 3.3 } * p.h,
    );
    if u <= stance {
        Gait {
            contact: true,
            offset: stride * (1.0 - 2.0 * u / stance),
            lift: 0.0,
        }
    } else {
        Gait {
            contact: false,
            offset: stride * (2.0 * smooth(q) - 1.0),
            lift: lift * (PI * q).sin().max(0.0).powf(1.3),
        }
    }
}

#[must_use]
pub fn bend(a: [f32; 2], b: [f32; 2], length: f32, sign: f32) -> [f32; 2] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let dist = dx.hypot(dy).max(0.001);
    let reach = length.max(dist * 0.5 + 0.04);
    let height = (reach * reach - dist * dist * 0.25).max(0.0).sqrt();
    [
        (a[0] + b[0]) * 0.5 + sign * dy / dist * height,
        (a[1] + b[1]) * 0.5 - sign * dx / dist * height,
    ]
}

pub fn apply_motion(p: &mut Pose) {
    if !p.side && matches!(p.state, ActionState::Sleep | ActionState::Swimming) {
        p.axial_rest = true;
        p.view_direction = if p.state == ActionState::Sleep {
            Direction::South
        } else {
            Direction::North
        };
        p.transform = if p.direction == Direction::North {
            [1.0, 0.0, 0.0, 0.82, 0.0, 5.76]
        } else {
            [-1.0, 0.0, 0.0, -0.82, 64.0, 58.24]
        };
        if p.state == ActionState::Swimming {
            p.shoulder_drop = 0.0;
        }
    }
    match p.state {
        ActionState::Walk | ActionState::Running => {
            let run = p.state == ActionState::Running;
            let bob = (1.0 - (p.phase * 2.0 - if run { PI * 0.75 } else { 0.0 }).cos()) * 0.5;
            let dy = if run { 1.2 } else { 0.55 } * (1.0 - bob) * p.h;
            p.head_y += dy;
            p.hip_y += dy;
            p.lean = if p.side {
                p.sign * if run { 1.6 } else { 0.35 } * p.h
            } else {
                0.0
            };
            p.head_offset = p.lean * 1.4;
        }
        ActionState::Sitting => {
            p.head_y += 0.22 * p.pulse;
            p.breath = 0.018 * p.pulse;
        }
        ActionState::Sleep => {
            p.head_y += 0.12 * p.pulse;
            p.breath = 0.025 * p.pulse;
        }
        ActionState::Reading => {
            p.page_turn = smooth((p.phase / TAU - 0.38) / 0.4);
            p.page_lift = (PI * p.page_turn).sin();
            p.book_center = [
                p.x + if p.side { p.sign * 7.0 } else { 0.0 },
                (p.head_y + 14.5).max(p.head_y + 18.0 * p.h) + 0.2 * p.cycle,
            ];
            p.book_half_w = if p.side { 3.2 } else { 5.4 };
        }
        ActionState::Eating => {
            let t = p.phase / TAU;
            p.bite = if t < 0.2 {
                0.0
            } else if t < 0.45 {
                smooth((t - 0.2) / 0.25)
            } else if t < 0.65 {
                1.0
            } else if t < 0.9 {
                1.0 - smooth((t - 0.65) / 0.25)
            } else {
                0.0
            };
            p.chewing = (0.45..0.65).contains(&t);
            p.food_size = if t < 0.55 { 1.0 } else { 0.68 };
        }
        _ => {}
    }
}
