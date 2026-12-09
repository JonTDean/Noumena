//! Live Avatar & Colony world wiring, button dispatchers, picking, and overlays.

pub(crate) mod actions;
pub(crate) mod drawers;
pub(crate) mod overlays;
pub(crate) mod picking;

pub(crate) use actions::{dispatch_action, send_designation_at, send_wc3_at};
pub(crate) use overlays::draw_colony_overlays;
pub(crate) use picking::handle_world_clicks;

use bevy::prelude::*;
use noumena_mod_sdk::{
    Coord,
    schema::{ItemKind, PawnCommand},
};
use noumena_server::ClientMessage;

use super::{AvatarDrawer, CommandHudState};
use crate::LocalServerHandle;
use crate::menu::MenuState;
use crate::menu::pages::title::TitleState;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::render::life::pawns::ColonyView;

pub(crate) fn command_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    title: Res<TitleState>,
    menu: Res<MenuState>,
    mut charter: ResMut<SessionCharter>,
    mut hud: ResMut<CommandHudState>,
) {
    if title.is_title() || menu.captures_input() || charter.roster.is_empty() {
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        charter.toggle_control_mode();
        (
            hud.architect_tab,
            hud.avatar_drawer,
            hud.armed_action,
            hud.active_command,
        ) = (None, None, None, None);
        return;
    }
    if charter.control_mode != ControlMode::Avatar {
        return;
    }
    const DIGITS: [KeyCode; 10] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
    ];
    for (i, key) in DIGITS.into_iter().enumerate() {
        if keys.just_pressed(key) {
            hud.active_tool = i;
        }
    }
    if keys.just_pressed(KeyCode::KeyE) {
        hud.avatar_drawer =
            (hud.avatar_drawer != Some(AvatarDrawer::Craft)).then_some(AvatarDrawer::Craft);
    } else if keys.just_pressed(KeyCode::KeyI) {
        hud.avatar_drawer =
            (hud.avatar_drawer != Some(AvatarDrawer::Inventory)).then_some(AvatarDrawer::Inventory);
    }
}

/// Mirrors live server pawn stats into `SessionCharter` and sends Tab / quick-act hotkeys.
#[allow(clippy::too_many_arguments)]
pub(crate) fn drive_dual_mode_world(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    title: Res<TitleState>,
    menu: Res<MenuState>,
    mut charter: ResMut<SessionCharter>,
    hud: Res<CommandHudState>,
    colony: Res<ColonyView>,
    server: Option<Res<LocalServerHandle>>,
) {
    if title.is_title() || menu.captures_input() {
        return;
    }
    for (idx, p) in colony.pawns.iter().enumerate() {
        if let Some(u) = charter.roster.get_mut(idx) {
            u.health_pct = p.health;
            u.stamina_pct = (100u16.saturating_sub(p.needs[1] / 10)) as u8;
            u.mood_pct = p.mood;
            [u.mining, u.craft, u.logistics, u.foraging] =
                [p.skills[0], p.skills[1], p.skills[2], p.skills[3]];
        }
    }
    let (Some(keys), Some(server)) = (keys, server) else {
        return;
    };
    let idx = if charter.control_mode == ControlMode::Avatar {
        charter.avatar_idx
    } else {
        charter.selected_idx
    };
    let Some((eid, pos)) = colony
        .pawns
        .get(idx)
        .or_else(|| colony.pawns.first())
        .map(|p| (p.id, p.pos))
    else {
        return;
    };
    if keys.just_pressed(KeyCode::Tab) {
        let _ = server.send(ClientMessage::PlayerCommand(
            PawnCommand::SetControlMode {
                avatar_mode: charter.control_mode == ControlMode::Avatar,
                avatar_entity: eid,
            }
            .encode(),
        ));
    }
    if charter.control_mode == ControlMode::Avatar && keys.just_pressed(KeyCode::KeyF) {
        let _ = server.send(ClientMessage::PlayerCommand(
            PawnCommand::AvatarToolUse {
                entity: eid,
                slot: hud.active_tool as u8,
                target: Coord {
                    x: pos.x,
                    y: pos.y + 1,
                    z: pos.z,
                },
            }
            .encode(),
        ));
    }
    if charter.control_mode == ControlMode::Avatar && keys.just_pressed(KeyCode::KeyC) {
        let _ = server.send(ClientMessage::PlayerCommand(
            PawnCommand::AvatarHandCraft {
                entity: eid,
                item: ItemKind::CutStone,
            }
            .encode(),
        ));
    }
}
