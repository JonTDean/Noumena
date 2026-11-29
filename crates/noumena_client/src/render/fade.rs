//! Opacity by distance below the current level.

pub const FADE_LEVELS: i32 = 4;

#[must_use]
pub fn fade_factor(depth_below: i32) -> f32 {
    if (0..=FADE_LEVELS).contains(&depth_below) {
        0.75_f32.powi(depth_below)
    } else {
        0.0
    }
}
