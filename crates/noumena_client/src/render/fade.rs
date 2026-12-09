//! Opacity by distance below the current level.

use bevy::prelude::*;

use super::RenderView;

pub use noumena_world::VIEW_LEVELS_BELOW as FADE_LEVELS;

#[must_use]
pub fn fade_factor(depth_below: i32) -> f32 {
    fade_factor_with_limit(depth_below, FADE_LEVELS)
}

#[must_use]
pub fn fade_factor_with_limit(depth_below: i32, limit: i32) -> f32 {
    if (0..=limit).contains(&depth_below) {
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
    debug: Option<Res<crate::menu::debug::DebugState>>,
    mut layers: Query<(
        Ref<SliceLayer>,
        &mut Transform,
        &MeshMaterial2d<ColorMaterial>,
    )>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let debug_changed = debug.as_ref().is_some_and(|d| d.is_changed());
    let limit = debug.as_ref().map_or(FADE_LEVELS, |d| d.fade_levels);
    for (slice, mut transform, handle) in &mut layers {
        if !view.is_changed() && !slice.is_added() && !debug_changed {
            continue;
        }
        let depth = view.level.saturating_sub(slice.level);
        let z = slice.offset - 2.0 * depth as f32;
        if transform.translation.z != z {
            transform.translation.z = z;
        }
        let visible = if slice.offset >= 1.65 {
            true
        } else {
            debug.as_ref().is_none_or(|d| {
                if slice.offset < 0.5 {
                    d.show_terrain
                } else if slice.offset < 1.25 {
                    d.show_water
                } else {
                    d.show_plants || d.show_animals
                }
            })
        };
        let alpha = if visible {
            fade_factor_with_limit(depth, limit)
        } else {
            0.0
        };
        let base = if (1.65..1.67).contains(&slice.offset) {
            Color::srgba(0.65, 0.90, 1.0, alpha * 0.72)
        } else {
            Color::WHITE.with_alpha(alpha)
        };
        if let Some(mut material) = materials.get_mut(&handle.0)
            && material.color != base
        {
            material.color = base;
        }
    }
}
