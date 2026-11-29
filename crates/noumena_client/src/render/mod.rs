//! View-scoped terrain and liquid rendering.

pub mod fade;
pub mod shade;
pub mod slices;

use bevy::prelude::*;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord};

use crate::{LocalServerPoll, ServerMessages};
use fade::FADE_LEVELS;
use slices::{SliceStore, receive_slices};

/// Visible tile bounds. The minimum is inclusive and the maximum is exclusive.
/// Keep these bounds in sync with the server's ViewRegion subscription.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderView {
    pub level: i32,
    pub min: IVec2,
    pub max: IVec2,
}

impl RenderView {
    fn contains(self, coord: ChunkCoord, level: i32) -> bool {
        let size = IVec2::splat(CHUNK_SIZE_XY);
        let xy = coord.0.xy();
        level >= 0
            && coord.0.z == level.div_euclid(CHUNK_SIZE_Z)
            && (self.level.saturating_sub(FADE_LEVELS)..=self.level).contains(&level)
            && xy.cmpge(IVec2::ZERO).all()
            && self.min.cmplt(self.max).all()
            && xy.cmpge(self.min.div_euclid(size)).all()
            && xy.cmple((self.max - IVec2::ONE).div_euclid(size)).all()
    }
}

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ServerMessages>()
            .init_resource::<RenderView>()
            .init_resource::<SliceStore>()
            .add_systems(Update, receive_slices.after(LocalServerPoll));
    }
}

/// Converts between world coordinates (south-positive) and Bevy's 2D coordinates (north-positive).
/// The same transform converts in both directions.
#[must_use]
pub fn world_to_render(position: Vec2) -> Vec2 {
    Vec2::new(position.x, -position.y)
}
