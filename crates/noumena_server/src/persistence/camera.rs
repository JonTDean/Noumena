//! The camera tile belongs to the world across standalone saves and protocol attachment.
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_world::WorldGen;

#[derive(Clone, Copy, Resource)]
pub(crate) struct CameraAnchor(pub Option<IVec3>);

impl CameraAnchor {
    pub(crate) fn fresh(world: &World) -> Self {
        let state = world.resource::<noumena_sim::ecology::EcologyState>();
        let focus = state.habitat().and_then(|habitat| {
            let center = habitat.min + (habitat.max - habitat.min) / 2;
            state
                .plants()
                .iter()
                .map(|(&id, p)| (id, p.position))
                .chain(state.animals().iter().map(|(&id, a)| (id, a.position)))
                .min_by_key(|(id, p)| (p.truncate().distance_squared(center), *id))
                .map(|(_, position)| position)
        });
        Self(focus)
    }
}

/// The saved tile, including the clamped default when a fresh world has no inhabitants.
pub fn camera_tile(world: &World) -> IVec3 {
    let anchor = world
        .get_resource::<CameraAnchor>()
        .copied()
        .unwrap_or_else(|| CameraAnchor::fresh(world));
    anchor.0.unwrap_or_else(|| {
        let config = &world.resource::<WorldGen>().config;
        let last = bevy_math::IVec3::new(
            config.width as i32,
            config.depth as i32,
            config.levels as i32,
        ) - bevy_math::IVec3::ONE;
        noumena_world::default_view_anchor(config).min(last)
    })
}
