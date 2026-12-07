//! Camera geometry in tile coordinates.

use noumena_world::PIXELS_PER_TILE;
pub use noumena_world::{DEFAULT_ZOOM, view_region};

pub fn clamp_level(level: i32, levels: u32) -> i32 {
    level.clamp(0, levels.saturating_sub(1) as i32)
}

pub fn clamp_zoom(zoom: f32) -> f32 {
    zoom.clamp(0.25, 4.0)
}

pub(super) fn projection_scale(zoom: f32) -> f32 {
    zoom / PIXELS_PER_TILE
}
