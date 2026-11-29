//! Camera geometry in tile coordinates.

use bevy::prelude::*;

const PIXELS_PER_TILE: f32 = 16.0;
pub const DEFAULT_ZOOM: f32 = 1.0;

pub fn clamp_level(level: i32, levels: u32) -> i32 {
    level.clamp(0, levels.saturating_sub(1) as i32)
}

pub fn clamp_zoom(zoom: f32) -> f32 {
    zoom.clamp(0.25, 4.0)
}

pub(super) fn projection_scale(zoom: f32) -> f32 {
    zoom / PIXELS_PER_TILE
}

/// Tile-space subscription for a viewport in logical pixels. Min is inclusive; max is exclusive.
pub fn view_region(
    center: Vec2,
    zoom: f32,
    window: Vec2,
    level: i32,
    levels_below: i32,
) -> (IVec3, IVec3) {
    let half = window * projection_scale(zoom) * 0.5;
    let min = (center - half).floor().as_ivec2();
    let max = (center + half).ceil().as_ivec2();
    (
        min.extend(level.saturating_sub(levels_below).max(0)),
        max.extend(level + 1),
    )
}
