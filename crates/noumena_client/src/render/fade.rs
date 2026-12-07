//! Opacity by distance below the current level.

use bevy::prelude::*;

use super::RenderView;

pub use noumena_world::VIEW_LEVELS_BELOW as FADE_LEVELS;

#[must_use]
pub fn fade_factor(depth_below: i32) -> f32 {
    if (0..=FADE_LEVELS).contains(&depth_below) {
        0.75_f32.powi(depth_below)
    } else {
        0.0
    }
}

#[derive(Component)]
pub(super) struct SliceLayer {
    pub level: i32,
    pub offset: f32,
}

pub(super) fn apply_fade(
    view: Res<RenderView>,
    mut layers: Query<(
        Ref<SliceLayer>,
        &mut Transform,
        &MeshMaterial2d<ColorMaterial>,
    )>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (slice, mut transform, handle) in &mut layers {
        if !view.is_changed() && !slice.is_added() {
            continue;
        }
        let depth = view.level.saturating_sub(slice.level);
        let z = slice.offset - 2.0 * depth as f32;
        if transform.translation.z != z {
            transform.translation.z = z;
        }
        let tint = Color::WHITE.with_alpha(fade_factor(depth));
        if let Some(mut material) = materials.get_mut(&handle.0)
            && material.color != tint
        {
            material.color = tint;
        }
    }
}
