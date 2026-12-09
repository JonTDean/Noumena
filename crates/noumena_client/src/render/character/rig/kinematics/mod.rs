//! Character pose evaluation, action overrides, and articulated motion curves.

pub mod actions;
pub mod motion;
mod props;

use super::geometry::head;
use crate::render::character::catalog::{
    ActionState, CharacterSpec, Direction, parts::RenderOptions,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub direction: Direction,
    pub view_direction: Direction,
    pub state: ActionState,
    pub h: f32,
    pub side: bool,
    pub sign: f32,
    pub phase: f32,
    pub cycle: f32,
    pub pulse: f32,
    pub forward: f32,
    pub swing: f32,
    pub work: f32,
    pub sitting: bool,
    pub sleeping: bool,
    pub axial_rest: bool,
    pub x: f32,
    pub head_y: f32,
    pub hip_y: f32,
    pub shoulders: f32,
    pub hips: f32,
    pub lean: f32,
    pub head_offset: f32,
    pub breath: f32,
    pub shoulder_drop: f32,
    pub transform: [f32; 6],
    pub page_turn: f32,
    pub page_lift: f32,
    pub book_center: [f32; 2],
    pub book_half_w: f32,
    pub bite: f32,
    pub chewing: bool,
    pub food_size: f32,
    pub mouth: [f32; 2],
}

#[must_use]
pub fn pose(spec: &CharacterSpec, direction: Direction, state: ActionState, time: f32) -> Pose {
    let preset = spec.preset();
    let head_extent: f32 = if matches!(
        preset.feature,
        "halo" | "horns" | "crest" | "crag" | "flame" | "wave" | "fin"
    ) {
        12.0
    } else if preset.ears == "cat" {
        11.0
    } else {
        7.0
    };
    let h = preset.height.min((58.0 - head_extent - 2.5) / 42.0);
    let side = matches!(direction, Direction::East | Direction::West);
    let sign = if direction == Direction::West {
        -1.0
    } else {
        1.0
    };
    let period = state.period();
    let phase = time.rem_euclid(period) * TAU / period;
    let swing = if state == ActionState::Walk {
        phase.sin()
    } else {
        0.0
    };
    let work = if state == ActionState::Work {
        (phase.sin() + 1.0) * 0.5
    } else {
        0.0
    };
    let (sitting, sleeping) = (state == ActionState::Sitting, state == ActionState::Sleep);
    let idle_bob = if state == ActionState::Idle {
        (phase.sin() * 0.5).round()
    } else {
        0.0
    };
    let head_y = 58.0 - 42.0 * h + if sitting { 9.0 * h } else { 0.0 } + idle_bob + work * 2.0;
    let x = 32.0 + if side { work * 3.0 * sign } else { 0.0 };
    let hip_y = if sitting {
        58.0 - 9.0 * h
    } else {
        58.0 - 15.0 * h
    };
    let transform = if sleeping {
        if matches!(direction, Direction::West | Direction::North) {
            [0.0, -1.0, 1.0, 0.0, 0.0, 70.0]
        } else {
            [0.0, 1.0, -1.0, 0.0, 64.0, 6.0]
        }
    } else {
        [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
    };
    let mut p = Pose {
        direction,
        view_direction: direction,
        state,
        h,
        side,
        sign,
        phase,
        cycle: 0.0,
        pulse: 0.0,
        forward: 1.0,
        swing,
        work,
        sitting,
        sleeping,
        axial_rest: false,
        x,
        head_y,
        hip_y,
        shoulders: 8.0 * preset.width * spec.sex.shoulders() * if side { 0.60 } else { 1.0 },
        hips: 5.0 * preset.width * spec.sex.hips() * if side { 0.60 } else { 1.0 },
        lean: 0.0,
        head_offset: 0.0,
        breath: 0.0,
        shoulder_drop: 3.0,
        transform,
        page_turn: 0.0,
        page_lift: 0.0,
        book_center: [32.0, 32.0],
        book_half_w: 5.0,
        bite: 0.0,
        chewing: false,
        food_size: 1.0,
        mouth: [32.0, 20.0],
    };
    actions::apply_pose(&mut p);
    if state == ActionState::Eating {
        let skull = head::resolve(spec, &RenderOptions::default());
        p.mouth = [
            p.x + if p.side {
                p.sign * (skull.projection - 0.35)
            } else {
                0.0
            },
            p.head_y + skull.depth - 2.1,
        ];
    }
    p
}
