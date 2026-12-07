//! Player controls for the camera and simulation speed.

use bevy::ecs::system::SystemParam;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollPixelsPerLine};
use bevy::prelude::*;
use noumena_server::ClientMessage;
use noumena_sim::SimSpeed;

use super::CameraState;
use super::view::{clamp_level, clamp_zoom};
use crate::{LatestServerStatus, LocalServerHandle};

const PAN_TILES_PER_SECOND: f32 = 32.0;

#[derive(SystemParam)]
pub(super) struct Controls<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    menu: Option<Res<'w, crate::menu::MenuState>>,
    benchmark: Option<Res<'w, super::ViewBenchmark>>,
}

impl Controls<'_> {
    fn allowed(&self, state: &CameraState) -> bool {
        state.seed.is_some()
            && self.benchmark.is_none()
            && !self.menu.as_ref().is_some_and(|menu| menu.captures_input())
    }
}

pub(super) fn navigate(
    mut state: ResMut<CameraState>,
    time: Res<Time>,
    controls: Controls,
    mut keyboard: MessageReader<KeyboardInput>,
    scroll: Res<AccumulatedMouseScroll>,
    scroll_ratio: Res<MouseScrollPixelsPerLine>,
) {
    if !controls.allowed(&state) {
        keyboard.clear();
        return;
    }
    let keys = &controls.keys;
    let axis = |positive, negative| {
        i32::from(keys.any_pressed(positive)) - i32::from(keys.any_pressed(negative))
    };
    let pan = Vec2::new(
        axis(
            [KeyCode::KeyD, KeyCode::ArrowRight],
            [KeyCode::KeyA, KeyCode::ArrowLeft],
        ) as f32,
        axis(
            [KeyCode::KeyS, KeyCode::ArrowDown],
            [KeyCode::KeyW, KeyCode::ArrowUp],
        ) as f32,
    );
    if pan != Vec2::ZERO {
        state.center = state.clamp_center(
            state.center + pan.normalize() * PAN_TILES_PER_SECOND * time.delta_secs() * state.zoom,
        );
    }
    let zoom_steps = scroll.to_lines(&scroll_ratio).delta.y;
    if zoom_steps != 0.0 {
        state.zoom = clamp_zoom(state.zoom * 0.8_f32.powf(zoom_steps));
    }
    let level_steps = keyboard
        .read()
        .filter(|event| event.state == ButtonState::Pressed && !event.repeat)
        .map(|event| match event.text.as_deref() {
            Some(">") => 1,
            Some("<") => -1,
            _ => 0,
        })
        .sum::<i32>()
        + i32::from(keys.just_pressed(KeyCode::PageUp))
        - i32::from(keys.just_pressed(KeyCode::PageDown));
    if level_steps != 0 {
        state.level = clamp_level(state.level.saturating_add(level_steps), state.config.levels);
    }
}

pub(super) fn change_speed(
    state: Res<CameraState>,
    controls: Controls,
    server: Res<LocalServerHandle>,
    latest: Res<LatestServerStatus>,
    mut resume: Local<SimSpeed>,
) {
    if !controls.allowed(&state) {
        return;
    }
    let keys = &controls.keys;
    let speed = if keys.just_pressed(KeyCode::Space) {
        let current = latest.0.map_or(SimSpeed::X1, |status| status.speed);
        if current == SimSpeed::Paused {
            Some(*resume)
        } else {
            *resume = current;
            Some(SimSpeed::Paused)
        }
    } else if keys.any_just_pressed([KeyCode::Digit1, KeyCode::Numpad1]) {
        Some(SimSpeed::X1)
    } else if keys.any_just_pressed([KeyCode::Digit2, KeyCode::Numpad2]) {
        Some(SimSpeed::X2)
    } else if keys.any_just_pressed([KeyCode::Digit3, KeyCode::Numpad3]) {
        Some(SimSpeed::X3)
    } else {
        None
    };
    if let Some(speed) = speed
        && server.send(ClientMessage::SetSpeed(speed)).is_err()
    {
        warn!("The local server disconnected before receiving the speed change.");
    }
}

#[cfg(feature = "dev")]
pub(super) fn breach(
    controls: Controls,
    state: Res<CameraState>,
    accepted: Res<crate::render::AcceptedWorld>,
    camera: Single<(&Camera, &GlobalTransform), With<super::WorldCamera>>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    server: Res<LocalServerHandle>,
) {
    if !controls.allowed(&state)
        || !controls.keys.just_pressed(KeyCode::KeyB)
        || accepted.is_changed()
    {
        return;
    }
    let (camera, transform) = *camera;
    if let Some(cursor) = window.cursor_position()
        && let Ok(world) = camera.viewport_to_world_2d(transform, cursor)
    {
        let tile = crate::render::world_to_render(world)
            .floor()
            .as_ivec2()
            .extend(state.level);
        if tile.xy().cmpge(IVec2::ZERO).all()
            && tile.x < state.config.width as i32
            && tile.y < state.config.depth as i32
            && server.send(ClientMessage::DebugBreach(tile)).is_err()
        {
            warn!("The local server disconnected before receiving the breach.");
        }
    }
}
