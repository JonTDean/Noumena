//! Live cursor reticle, target marker, colonist selection rings, hero halos, and zone overlays.

use bevy::prelude::*;

use super::drawers::ArmedWorldAction;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::menu::pages::title::command::CommandHudState;
use crate::render::{RenderView, fade::FADE_LEVELS, life::pawns::ColonyView, world_to_render};

/// Draws hover cursor reticle, click target markers, colonist rings, hero halos, and zone outlines.
pub(crate) fn draw_colony_overlays(
    mut gizmos: Gizmos,
    view: Res<RenderView>,
    colony: Res<ColonyView>,
    charter: Res<SessionCharter>,
    hud: Res<CommandHudState>,
) {
    if let Some(tile) = hud.hovered_tile
        && tile.z == view.level
    {
        let center = world_to_render(Vec2::new(tile.x as f32 + 0.5, tile.y as f32 + 0.5));
        let col = if charter.control_mode == ControlMode::Avatar {
            if hud.active_tool == 9 {
                Color::srgba(0.48, 0.88, 0.56, 0.90)
            } else {
                Color::srgba(0.95, 0.78, 0.34, 0.92)
            }
        } else {
            match hud.armed_action {
                Some(ArmedWorldAction::Designate(_)) => Color::srgba(0.45, 0.82, 0.96, 0.95),
                Some(ArmedWorldAction::Wc3Order(_)) => Color::srgba(0.95, 0.72, 0.32, 0.95),
                None => Color::srgba(0.86, 0.90, 0.84, 0.45),
            }
        };
        gizmos.rect_2d(center, Vec2::splat(0.96), col);
    }

    if let Some(target) = hud.last_target
        && target.z == view.level
    {
        let c = world_to_render(Vec2::new(target.x as f32 + 0.5, target.y as f32 + 0.5));
        gizmos.circle_2d(c, 0.36, Color::srgba(0.55, 0.94, 0.62, 0.85));
    }

    for (idx, p) in colony.pawns.iter().enumerate() {
        let center = world_to_render(Vec2::new(p.pos.x as f32 + 0.5, p.pos.y as f32 + 0.5));
        if p.pos.z != view.level {
            if (p.pos.z - view.level).abs() <= FADE_LEVELS + 2 {
                gizmos.circle_2d(center, 0.44, Color::srgba(0.95, 0.78, 0.32, 0.55));
            }
            continue;
        }
        let active_idx = if charter.control_mode == ControlMode::Avatar {
            charter.avatar_idx
        } else {
            charter.selected_idx
        };
        let selected = idx == active_idx || colony.selected_ids.contains(&p.id);
        if selected {
            gizmos.circle_2d(center, 0.54, Color::srgba(0.42, 0.92, 0.52, 0.96));
        } else {
            gizmos.circle_2d(center, 0.46, Color::srgba(0.75, 0.86, 0.94, 0.68));
        }
        if p.is_hero {
            gizmos.circle_2d(center, 0.65, Color::srgba(0.96, 0.78, 0.30, 0.92));
        }
    }

    for &(_, pos, _, built) in &colony.blueprints {
        if pos.z == view.level && !built {
            let c = world_to_render(Vec2::new(pos.x as f32 + 0.5, pos.y as f32 + 0.5));
            gizmos.rect_2d(c, Vec2::splat(0.92), Color::srgba(0.45, 0.82, 0.96, 0.80));
        }
    }

    for &(min, max, kind) in &colony.zones {
        if min.z == view.level {
            let w = (max.x - min.x + 1) as f32;
            let h = (max.y - min.y + 1) as f32;
            let c = world_to_render(Vec2::new(min.x as f32 + w * 0.5, min.y as f32 + h * 0.5));
            let col = if kind == 1 {
                Color::srgba(0.46, 0.82, 0.44, 0.72)
            } else {
                Color::srgba(0.84, 0.72, 0.34, 0.72)
            };
            gizmos.rect_2d(c, Vec2::new(w, h), col);
        }
    }
}
