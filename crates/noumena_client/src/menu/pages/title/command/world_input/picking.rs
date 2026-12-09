//! UI-guarded mouse tile picking, click-to-move/act in Avatar Mode, and smart orders in Colony Mode.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::window::PrimaryWindow;
use noumena_mod_sdk::{
    Coord,
    schema::{PawnCommand, TacticalOrder},
};
use noumena_server::ClientMessage;

use super::drawers::ArmedWorldAction;
use super::{send_designation_at, send_wc3_at};
use crate::LocalServerHandle;
use crate::camera::{CameraState, WorldCamera};
use crate::menu::MenuState;
use crate::menu::pages::title::TitleState;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::menu::pages::title::command::{CommandHudState, TOOLBELT_LABELS, WC3_COMMANDS};
use crate::render::{RenderView, life::pawns::ColonyView, world_to_render};

#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_world_clicks(
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    title: Res<TitleState>,
    mut menu: ResMut<MenuState>,
    mut charter: ResMut<SessionCharter>,
    mut hud: ResMut<CommandHudState>,
    view: Res<RenderView>,
    colony: Res<ColonyView>,
    mut camera_state: Option<ResMut<CameraState>>,
    cameras: Query<(&Camera, &GlobalTransform), With<WorldCamera>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    hovered_ui: Query<&Hovered>,
    pressed_ui: Query<(), With<Pressed>>,
    server: Option<Res<LocalServerHandle>>,
) {
    if title.is_title() || menu.captures_input() {
        hud.hovered_tile = None;
        return;
    }

    // Auto-focus camera on the first live colonist when a newly embarked colony arrives.
    if !colony.pawns.is_empty() && hud.auto_focused_tick.is_none() {
        hud.auto_focused_tick = Some(colony.tick);
        if let Some(cam) = camera_state.as_deref_mut()
            && let Some(hero) = colony
                .pawns
                .iter()
                .find(|p| p.is_hero)
                .or(colony.pawns.first())
        {
            cam.focus_tile(hero.pos);
        }
    } else if colony.pawns.is_empty() && hud.auto_focused_tick.is_some() {
        hud.auto_focused_tick = None;
    }

    if keys
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::Home))
        && let Some(cam) = camera_state.as_deref_mut()
        && let Some(hero) = colony
            .pawns
            .iter()
            .find(|p| p.is_hero)
            .or(colony.pawns.first())
    {
        cam.focus_tile(hero.pos);
    }

    let ui_hovered = hovered_ui.iter().any(Hovered::get) || !pressed_ui.is_empty();
    if ui_hovered {
        hud.hovered_tile = None;
        return;
    }

    let (Ok((camera, transform)), Ok(window)) = (cameras.single(), windows.single()) else {
        hud.hovered_tile = None;
        return;
    };
    let hovered = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(transform, cursor).ok())
        .map(|world| world_to_render(world).floor().as_ivec2().extend(view.level));
    hud.hovered_tile = hovered;

    let (Some(mouse), Some(server), Some(tile)) = (mouse, server, hovered) else {
        return;
    };
    let left = mouse.just_pressed(MouseButton::Left);
    let right = mouse.just_pressed(MouseButton::Right);
    if !left && !right {
        return;
    }
    let coord = Coord {
        x: tile.x,
        y: tile.y,
        z: tile.z,
    };

    if charter.control_mode == ControlMode::Avatar {
        let Some(avatar) = colony
            .pawns
            .get(charter.avatar_idx)
            .or_else(|| colony.pawns.first())
        else {
            return;
        };
        hud.last_target = Some(tile);
        if right || hud.active_tool == 9 {
            let cmd = PawnCommand::UnitOrder {
                entity: avatar.id,
                order: TacticalOrder::Move(coord),
            }
            .encode();
            let _ = server.send(ClientMessage::PlayerCommand(cmd));
            menu.notice = format!("Avatar moving to ({}, {}, z{})", tile.x, tile.y, tile.z);
        } else if left {
            let cmd = PawnCommand::AvatarToolUse {
                entity: avatar.id,
                slot: hud.active_tool as u8,
                target: coord,
            }
            .encode();
            let _ = server.send(ClientMessage::PlayerCommand(cmd));
            let (_, lbl) = TOOLBELT_LABELS[hud.active_tool.min(9)];
            menu.notice = format!("Avatar {lbl} at ({}, {}, z{})", tile.x, tile.y, tile.z);
        }
        return;
    }

    // Colony Mode click handling.
    if right {
        if hud.armed_action.take().is_some() {
            hud.active_command = None;
            menu.notice = "Armed action cancelled.".into();
            return;
        }
        if let Some(p) = colony
            .pawns
            .get(charter.selected_idx)
            .or_else(|| colony.pawns.first())
        {
            hud.last_target = Some(tile);
            let cmd = PawnCommand::UnitOrder {
                entity: p.id,
                order: TacticalOrder::Move(coord),
            }
            .encode();
            let _ = server.send(ClientMessage::PlayerCommand(cmd));
            menu.notice = format!("Move order to ({}, {}, z{})", tile.x, tile.y, tile.z);
        }
        return;
    }

    if left {
        match hud.armed_action {
            Some(ArmedWorldAction::Designate(kind)) => {
                hud.last_target = Some(tile);
                send_designation_at(kind, tile, &server);
                menu.notice = format!("Designated at ({}, {}, z{})", tile.x, tile.y, tile.z);
            }
            Some(ArmedWorldAction::Wc3Order(idx)) => {
                hud.last_target = Some(tile);
                send_wc3_at(idx, coord, &charter, Some(&colony), Some(&server));
                let (_, lbl) = WC3_COMMANDS[idx.min(8)];
                menu.notice = format!("{lbl} at ({}, {}, z{})", tile.x, tile.y, tile.z);
                hud.armed_action = None;
                hud.active_command = None;
            }
            None => {
                if let Some((idx, p)) = colony.pawns.iter().enumerate().find(|(_, p)| {
                    (p.pos.x - tile.x).abs() <= 1
                        && (p.pos.y - tile.y).abs() <= 1
                        && (p.pos.z - tile.z).abs() <= 2
                }) {
                    charter.selected_idx = idx;
                    if let Some(cam) = camera_state.as_deref_mut()
                        && p.pos.z != view.level
                    {
                        cam.focus_tile(p.pos);
                    }
                    menu.notice = format!(
                        "Selected {}",
                        charter
                            .roster
                            .get(idx)
                            .map_or(p.name.as_str(), |u| u.name.as_str())
                    );
                }
            }
        }
    }
}
