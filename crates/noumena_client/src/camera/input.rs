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
    title: Option<Res<'w, crate::menu::TitleState>>,
    benchmark: Option<Res<'w, super::ViewBenchmark>>,
}

impl Controls<'_> {
    fn allowed(&self, state: &CameraState) -> bool {
        state.seed.is_some()
            && self.benchmark.is_none()
            && !self.title.as_ref().is_some_and(|title| title.is_title())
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
    settings: Option<Res<crate::menu::settings::ClientSettings>>,
) {
    if !controls.allowed(&state) {
        keyboard.clear();
        return;
    }
    let pan_speed = settings
        .as_ref()
        .map_or(PAN_TILES_PER_SECOND, |s| s.pan_speed);
    let zoom_sens = settings.as_ref().map_or(1.0, |s| s.zoom_sensitivity);
    let invert_zoom = settings.as_ref().is_some_and(|s| s.invert_zoom);
    let keys = &controls.keys;
    let axis = |positive, negative| {
        i32::from(keys.any_pressed(positive)) - i32::from(keys.any_pressed(negative))
    };
    let kb = settings.as_ref().map(|s| &s.key_bindings);
    let bind = |s: Option<&str>, fallback| {
        s.and_then(crate::menu::settings::KeyBindings::key_code)
            .unwrap_or(fallback)
    };
    let pan = Vec2::new(
        axis(
            [
                bind(kb.map(|k| k.pan_right.as_str()), KeyCode::KeyD),
                KeyCode::ArrowRight,
            ],
            [
                bind(kb.map(|k| k.pan_left.as_str()), KeyCode::KeyA),
                KeyCode::ArrowLeft,
            ],
        ) as f32,
        axis(
            [
                bind(kb.map(|k| k.pan_down.as_str()), KeyCode::KeyS),
                KeyCode::ArrowDown,
            ],
            [
                bind(kb.map(|k| k.pan_up.as_str()), KeyCode::KeyW),
                KeyCode::ArrowUp,
            ],
        ) as f32,
    );
    if pan != Vec2::ZERO {
        state.center = state.clamp_center(
            state.center + pan.normalize() * pan_speed * time.delta_secs() * state.zoom,
        );
    }
    let raw_scroll = scroll.to_lines(&scroll_ratio).delta.y;
    let zoom_steps = if invert_zoom { -raw_scroll } else { raw_scroll } * zoom_sens;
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
    charter: Option<Res<crate::menu::SessionCharter>>,
    mut resume: Local<SimSpeed>,
) {
    if !controls.allowed(&state) {
        return;
    }
    let avatar_digits = charter.as_ref().is_some_and(|c| {
        !c.roster.is_empty() && c.control_mode == crate::menu::ControlMode::Avatar
    });
    let keys = &controls.keys;
    let speed = if keys.just_pressed(KeyCode::Space) {
        let current = latest.0.map_or(SimSpeed::X1, |status| status.speed);
        if current == SimSpeed::Paused {
            Some(*resume)
        } else {
            *resume = current;
            Some(SimSpeed::Paused)
        }
    } else if !avatar_digits && keys.any_just_pressed([KeyCode::Digit1, KeyCode::Numpad1]) {
        Some(SimSpeed::X1)
    } else if !avatar_digits && keys.any_just_pressed([KeyCode::Digit2, KeyCode::Numpad2]) {
        Some(SimSpeed::X2)
    } else if !avatar_digits && keys.any_just_pressed([KeyCode::Digit3, KeyCode::Numpad3]) {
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

#[allow(clippy::too_many_arguments)]
pub(super) fn breach(
    controls: Controls,
    state: Res<CameraState>,
    accepted: Res<crate::render::AcceptedWorld>,
    settings: Option<Res<crate::menu::settings::ClientSettings>>,
    debug: Option<Res<crate::menu::debug::DebugState>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    cameras: Query<(&Camera, &GlobalTransform), With<super::WorldCamera>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    server: Res<LocalServerHandle>,
) {
    let debug_armed = settings.as_ref().is_some_and(|s| s.debug_enabled)
        && debug.as_ref().is_some_and(|d| d.cursor_breach_armed);
    let key_b = controls.keys.just_pressed(KeyCode::KeyB)
        && (cfg!(feature = "dev") || settings.as_ref().is_some_and(|s| s.debug_enabled));
    let clicked = debug_armed && mouse.is_some_and(|m| m.just_pressed(MouseButton::Left));
    if !controls.allowed(&state) || !(key_b || clicked) || accepted.is_changed() {
        return;
    }
    let (Ok((camera, transform)), Ok(window)) = (cameras.single(), windows.single()) else {
        return;
    };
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
