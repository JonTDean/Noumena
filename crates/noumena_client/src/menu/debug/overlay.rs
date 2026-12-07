//! Cursor tile inspection and 2D Gizmos overlays for chunk grids and render bounds.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord, LiquidKind};

use super::{DebugState, InspectedTile};
use crate::camera::WorldCamera;
use crate::menu::settings::ClientSettings;
use crate::render::slices::SliceStore;
use crate::render::{RenderView, world_to_render};

pub(crate) fn update_hovered_tile(
    settings: Res<ClientSettings>,
    view: Res<RenderView>,
    store: Res<SliceStore>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<WorldCamera>>,
    mut debug: ResMut<DebugState>,
) {
    let want_inspect = settings.show_cursor_inspector
        || (settings.debug_enabled && (debug.show_tile_inspector || debug.cursor_breach_armed));
    if !want_inspect {
        if debug.hovered_tile.is_some() {
            debug.hovered_tile = None;
        }
        return;
    }
    let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(world) = camera.viewport_to_world_2d(transform, cursor) else {
        return;
    };
    let pos = world_to_render(world).floor().as_ivec2().extend(view.level);
    let next = store.tile_at(pos).map(|tile| InspectedTile {
        pos,
        chunk: ChunkCoord::of(pos),
        material: store.material_name(tile.material()).to_owned(),
        shape: tile.shape(),
        water_depth: if tile.liquid_kind() == LiquidKind::Water {
            tile.liquid_depth()
        } else {
            0
        },
    });
    if debug.hovered_tile != next {
        debug.hovered_tile = next;
    }
}

pub(crate) fn draw_debug_overlays(
    settings: Res<ClientSettings>,
    debug: Res<DebugState>,
    view: Res<RenderView>,
    mut gizmos: Gizmos,
) {
    if !settings.debug_enabled {
        return;
    }
    let palette = settings.palette();
    if debug.show_chunk_grid && view.min.cmplt(view.max).all() {
        let size = CHUNK_SIZE_XY;
        let x0 = view.min.x.div_euclid(size) * size;
        let x1 = (view.max.x.div_euclid(size) + 1) * size;
        let y0 = view.min.y.div_euclid(size) * size;
        let y1 = (view.max.y.div_euclid(size) + 1) * size;
        let grid_color = Color::srgba(
            palette.accent[0],
            palette.accent[1],
            palette.accent[2],
            0.35,
        );
        for x in (x0..=x1).step_by(size as usize) {
            let a = world_to_render(Vec2::new(x as f32, y0 as f32));
            let b = world_to_render(Vec2::new(x as f32, y1 as f32));
            gizmos.line_2d(a, b, grid_color);
        }
        for y in (y0..=y1).step_by(size as usize) {
            let a = world_to_render(Vec2::new(x0 as f32, y as f32));
            let b = world_to_render(Vec2::new(x1 as f32, y as f32));
            gizmos.line_2d(a, b, grid_color);
        }
    }
    if debug.show_render_bounds && view.min.cmplt(view.max).all() {
        let tl = world_to_render(view.min.as_vec2());
        let br = world_to_render(view.max.as_vec2());
        let center = (tl + br) * 0.5;
        let ext = (br - tl).abs();
        let color = Color::srgba(
            palette.warning[0],
            palette.warning[1],
            palette.warning[2],
            0.85,
        );
        gizmos.rect_2d(Isometry2d::from_translation(center), ext, color);
    }
    if (debug.show_tile_inspector || debug.cursor_breach_armed)
        && let Some(tile) = &debug.hovered_tile
    {
        let center = world_to_render(tile.pos.xy().as_vec2() + Vec2::splat(0.5));
        let color = if debug.cursor_breach_armed {
            Color::srgba(
                palette.danger[0],
                palette.danger[1],
                palette.danger[2],
                0.95,
            )
        } else {
            Color::srgba(
                palette.accent[0],
                palette.accent[1],
                palette.accent[2],
                0.90,
            )
        };
        let size = if debug.cursor_breach_armed {
            Vec2::splat(3.0)
        } else {
            Vec2::ONE
        };
        gizmos.rect_2d(Isometry2d::from_translation(center), size, color);
    }
}
