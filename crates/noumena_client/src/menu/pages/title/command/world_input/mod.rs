//! Live Avatar Mode (WASD + toolbelt) and Colony Mode (WC3 orders + overlays) world wiring.

use bevy::prelude::*;
use noumena_mod_sdk::{
    Coord,
    schema::{HeroAbilityKind, ItemKind, PawnCommand, StructureKind, TacticalOrder},
};
use noumena_server::ClientMessage;

use super::CommandHudState;
use crate::LocalServerHandle;
use crate::menu::MenuState;
use crate::menu::pages::title::TitleState;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::render::{RenderView, life::pawns::ColonyView, world_to_render};

/// Sends live server-authoritative Avatar WASD movement and WC3/Avatar overlays each frame.
#[allow(clippy::too_many_arguments)]
pub(crate) fn drive_dual_mode_world(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    time: Option<Res<Time>>,
    title: Res<TitleState>,
    menu: Res<MenuState>,
    mut charter: ResMut<SessionCharter>,
    hud: Res<CommandHudState>,
    colony: Res<ColonyView>,
    server: Option<Res<LocalServerHandle>>,
    mut move_cd: Local<f32>,
) {
    if title.is_title() || menu.captures_input() {
        return;
    }
    // Mirror live server pawn vitals back into charter roster for crisp HUD readouts.
    for (idx, p) in colony.pawns.iter().enumerate() {
        if let Some(u) = charter.roster.get_mut(idx) {
            u.health_pct = p.health;
            u.stamina_pct = (100u16.saturating_sub(p.needs[1] / 10)) as u8;
            u.mood_pct = p.mood;
            u.mining = p.skills[0];
            u.craft = p.skills[1];
            u.logistics = p.skills[2];
            u.foraging = p.skills[3];
        }
    }
    let (Some(keys), Some(server)) = (keys, server) else {
        return;
    };
    let dt = time.as_ref().map_or(0.016, |t| t.delta_secs());
    *move_cd = (*move_cd - dt).max(0.0);

    let active_entity = colony
        .pawns
        .get(if charter.control_mode == ControlMode::Avatar {
            charter.avatar_idx
        } else {
            charter.selected_idx
        })
        .or_else(|| colony.pawns.first())
        .map(|p| (p.id, p.pos, p.calling));

    if keys.just_pressed(KeyCode::Tab)
        && let Some((eid, _, _)) = active_entity
    {
        let cmd = PawnCommand::SetControlMode {
            avatar_mode: charter.control_mode == ControlMode::Avatar,
            avatar_entity: eid,
        }
        .encode();
        let _ = server.send(ClientMessage::PlayerCommand(cmd));
    }

    if charter.control_mode == ControlMode::Avatar
        && let Some((eid, pos, _)) = active_entity
    {
        let dx = i8::from(keys.pressed(KeyCode::KeyD)) - i8::from(keys.pressed(KeyCode::KeyA));
        let dy = i8::from(keys.pressed(KeyCode::KeyS)) - i8::from(keys.pressed(KeyCode::KeyW));
        if (dx != 0 || dy != 0) && *move_cd <= 0.0 {
            *move_cd = 0.14;
            let sprint = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let cmd = PawnCommand::AvatarMove {
                entity: eid,
                dx,
                dy,
                dz: 0,
                sprint,
            }
            .encode();
            let _ = server.send(ClientMessage::PlayerCommand(cmd));
        }
        if keys.just_pressed(KeyCode::KeyF) {
            let target = Coord {
                x: pos.x + i32::from(dx),
                y: pos.y + i32::from(dy.max(1)),
                z: pos.z,
            };
            let cmd = PawnCommand::AvatarToolUse {
                entity: eid,
                slot: hud.active_tool as u8,
                target,
            }
            .encode();
            let _ = server.send(ClientMessage::PlayerCommand(cmd));
        }
        if keys.just_pressed(KeyCode::KeyC) {
            let cmd = PawnCommand::AvatarHandCraft {
                entity: eid,
                item: ItemKind::CutStone,
            }
            .encode();
            let _ = server.send(ClientMessage::PlayerCommand(cmd));
        }
    }
}

/// Dispatches a WC3 Command Card button click directly to the authoritative server.
pub(crate) fn send_wc3_order(
    idx: usize,
    charter: &SessionCharter,
    colony: Option<&ColonyView>,
    server: Option<&LocalServerHandle>,
) {
    let (Some(colony), Some(server)) = (colony, server) else {
        return;
    };
    let Some(p) = colony
        .pawns
        .get(charter.selected_idx)
        .or_else(|| colony.pawns.first())
    else {
        return;
    };
    let target = Coord {
        x: p.pos.x + 2,
        y: p.pos.y,
        z: p.pos.z,
    };
    let order = match idx {
        0 => TacticalOrder::Move(target),
        1 => TacticalOrder::Stop,
        2 => TacticalOrder::Hold,
        3 => TacticalOrder::AttackMove(target),
        4 => TacticalOrder::Patrol(target),
        5 => TacticalOrder::Gather(target),
        6 => TacticalOrder::Build(target, StructureKind::Wall),
        7 => TacticalOrder::Rally(target),
        _ => TacticalOrder::HeroAbility(
            HeroAbilityKind::from_u8(p.calling % 5).unwrap_or(HeroAbilityKind::SurveyPulse),
            target,
        ),
    };
    let cmd = PawnCommand::UnitOrder {
        entity: p.id,
        order,
    }
    .encode();
    let _ = server.send(ClientMessage::PlayerCommand(cmd));
}

/// Draws WC3 selection rings, Hero halos, blueprint ghosts, and stockpile zone outlines.
pub(crate) fn draw_colony_overlays(
    mut gizmos: Gizmos,
    view: Res<RenderView>,
    colony: Res<ColonyView>,
    charter: Res<SessionCharter>,
) {
    for (idx, p) in colony.pawns.iter().enumerate() {
        if p.pos.z != view.level {
            continue;
        }
        let center = world_to_render(Vec2::new(p.pos.x as f32 + 0.5, p.pos.y as f32 + 0.5));
        let selected = idx == charter.selected_idx || colony.selected_ids.contains(&p.id);
        if selected {
            gizmos.circle_2d(center, 0.52, Color::srgba(0.50, 0.78, 0.48, 0.92));
        }
        if p.is_hero {
            gizmos.circle_2d(center, 0.62, Color::srgba(0.86, 0.72, 0.36, 0.85));
        }
    }
    for &(_, pos, _) in &colony.blueprints {
        if pos.z == view.level {
            let c = world_to_render(Vec2::new(pos.x as f32 + 0.5, pos.y as f32 + 0.5));
            gizmos.rect_2d(c, Vec2::splat(0.9), Color::srgba(0.45, 0.76, 0.88, 0.85));
        }
    }
    for &(min, max, _) in &colony.zones {
        if min.z == view.level {
            let w = (max.x - min.x + 1) as f32;
            let h = (max.y - min.y + 1) as f32;
            let c = world_to_render(Vec2::new(min.x as f32 + w * 0.5, min.y as f32 + h * 0.5));
            gizmos.rect_2d(c, Vec2::new(w, h), Color::srgba(0.75, 0.68, 0.35, 0.65));
        }
    }
}
