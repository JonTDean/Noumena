//! Action pose adjustments and limb target overrides.

pub use super::props::props;

use super::{Pose, motion};
use crate::render::character::catalog::{ActionState, Direction};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropLayer {
    All,
    Support,
    Food,
}

pub fn apply_pose(p: &mut Pose) {
    p.cycle = p.phase.sin();
    p.pulse = (1.0 - p.phase.cos()) * 0.5;
    p.forward = if p.side {
        p.sign
    } else if p.direction == Direction::North {
        1.0
    } else {
        -1.0
    };
    match p.state {
        ActionState::Running => p.swing = p.cycle,
        ActionState::Mining => p.head_y += p.pulse * 3.0,
        ActionState::Farming => p.head_y += 2.0 + p.pulse * 2.0,
        ActionState::Flying => p.head_y += p.pulse,
        ActionState::Reading => p.head_y += 1.0,
        ActionState::Swimming => {
            p.transform = if matches!(p.direction, Direction::West | Direction::North) {
                [0.0, -1.0, 1.0, 0.0, 0.0, 64.0]
            } else {
                [0.0, 1.0, -1.0, 0.0, 64.0, 0.0]
            };
        }
        _ => {}
    }
    motion::apply_motion(p);
}

pub fn leg(p: &Pose, s: f32, hip: [f32; 2], knee: &mut [f32; 2], foot: &mut [f32; 2]) {
    match p.state {
        ActionState::Swimming => {
            *foot = [p.x + s * (3.0 + 4.0 * p.cycle), 56.0 + s * p.cycle];
            *knee = [
                p.x + s * (p.hips + 2.0 * p.cycle),
                (p.hip_y + foot[1]) * 0.5,
            ];
        }
        ActionState::Flying => {
            *foot = [p.x + s * (p.hips + 1.0), 52.0 + s * p.cycle];
            *knee = [p.x + s * (p.hips + 2.0), p.hip_y + 4.0];
        }
        _ => {}
    }
    motion::leg_motion(p, s, hip, knee, foot);
}

pub fn arm(
    p: &Pose,
    s: f32,
    shoulder: [f32; 2],
    knee: [f32; 2],
    hand: &mut [f32; 2],
    elbow: &mut [f32; 2],
) {
    let primary = (if p.view_direction == Direction::North {
        -s
    } else {
        s
    }) < 0.0;
    let (x, head_y, hip_y, f) = (p.x, p.head_y, p.hip_y, p.forward);
    match p.state {
        ActionState::Attacking if primary => {
            *hand = [
                x + f * (7.0 + 7.0 * p.pulse),
                head_y + (12.0 + 8.0 * p.pulse) * p.h,
            ];
        }
        ActionState::Mining => {
            let off_x = if primary { 0.0 } else { 3.0 };
            let off_y = if primary { 0.0 } else { 4.0 };
            *hand = [
                x + f * (8.0 + 5.0 * p.pulse - off_x),
                head_y + (13.0 + 8.0 * p.pulse + off_y) * p.h,
            ];
        }
        ActionState::Farming => {
            *hand = [
                x + f * if primary { 9.0 } else { 5.0 },
                hip_y - 5.0 + 3.0 * p.pulse + if primary { 0.0 } else { 3.0 },
            ];
        }
        ActionState::Swimming => {
            *hand = [
                x + s * (7.0 + 8.0 * p.pulse),
                (head_y + 4.0 - 7.0 * p.cycle).max(5.0),
            ];
        }
        ActionState::Flying => {
            *hand = [
                x + s * (p.shoulders + 5.0 + 2.0 * p.cycle),
                head_y + 14.0 + 2.0 * p.phase.cos(),
            ];
        }
        ActionState::Casting => {
            *hand = [x + s * (p.shoulders + 4.0), head_y + 8.0 + 3.0 * p.cycle];
        }
        _ => {}
    }
    motion::arm_motion(p, s, shoulder, knee, hand, elbow, primary);
}
