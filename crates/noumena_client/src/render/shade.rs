//! Shading from a north-to-south, west-to-east neighbourhood of ground heights.

use bevy::prelude::IVec3;
use noumena_world::Shape;

use super::fade::FADE_LEVELS;
use super::slices::SliceStack;
/// A normalized, northwest-facing light at 45° with flat terrain calibrated to 1.
#[must_use]
pub fn hillshade(n: [[Option<i32>; 3]; 3]) -> f32 {
    let Some(centre) = n[1][1] else {
        return 1.0;
    };
    let [[nw, north, ne], [west, _, east], [sw, south, se]] = n.map(|row| {
        row.map(|height| (i64::from(height.unwrap_or(centre)) - i64::from(centre)) as f32)
    });
    let dx = (ne + 2.0 * east + se - nw - 2.0 * west - sw) / 8.0;
    let dy = (sw + 2.0 * south + se - nw - 2.0 * north - ne) / 8.0;
    // Measure the horizontal response to the 45° northwest light. Adding this
    // response to the flat baseline preserves contrast as the normal tilts.
    let horizontal = 0.5 * (dx + dy) / (1.0 + dx * dx + dy * dy).sqrt();
    let strength = horizontal / std::f32::consts::FRAC_1_SQRT_2;
    let range = if strength < 0.0 { 0.45 } else { 0.25 };
    (1.0 + range * strength).clamp(0.55, 1.25)
}

/// Whole-level drops around the centre, in north, east, south, west order.
#[must_use]
pub fn drop_edges(n: [[Option<i32>; 3]; 3]) -> [bool; 4] {
    [n[0][1], n[1][2], n[2][1], n[1][0]]
        .map(|height| matches!((height, n[1][1]), (Some(other), Some(centre)) if other < centre))
}

/// The shaded colour of the tile or one of its drop edges.
#[must_use]
pub fn tile_color(base: [u8; 3], shade: f32, edges: [bool; 4]) -> [u8; 4] {
    let factor = shade * if edges.contains(&true) { 0.6 } else { 1.0 };
    let [r, g, b] = base.map(|channel| (f32::from(channel) * factor).round() as u8);
    [r, g, b, 255]
}

/// Water depth is carried by both the shade of blue and its opacity.
#[must_use]
pub fn liquid_color(depth: u8) -> [u8; 4] {
    let step = depth.clamp(1, 7) - 1;
    let alpha = 160 + (u16::from(step) * 70 / 6) as u8;
    [58 - step * 4, 145 - step * 10, 218 - step * 12, alpha]
}

/// Highest received ground, or the highest ground possible under a known-open shaft.
/// Missing samples below an open rim stop the guaranteed drop at the first gap.
#[must_use]
pub fn ground_heights(levels: &SliceStack<'_>, x: i32, y: i32) -> Option<i32> {
    let top = levels.level;
    let mut open_bound = None;
    for level in (top.saturating_sub(FADE_LEVELS).max(0)..=top).rev() {
        if let Some(tile) = levels.tile_at(IVec3::new(x, y, level)) {
            if tile.shape() != Shape::Open {
                return Some(open_bound.unwrap_or(level).max(level));
            }
            if level == top || open_bound == Some(level) {
                open_bound = Some(level - 1);
            }
        }
    }
    open_bound
}
