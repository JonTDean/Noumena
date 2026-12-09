//! View-scoped terrain and liquid rendering.

pub mod character;
pub mod fade;
pub(crate) mod life;
pub use life::LifeBatch;
pub mod shade;
pub mod slices;
pub use life::icons::{IconCatalog, IconCategory, IconId, IconMeta, IconSlot};

use bevy::prelude::*;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, WorldConfig};

use crate::{LocalServerDrain, LocalServerPoll, ServerMessages};
use fade::{FADE_LEVELS, apply_fade};
use slices::{RenderedSlices, SliceStore, evict_slices, receive_slices, spawn_or_update};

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

/// A world reset whose materials the renderer accepted.
pub(crate) struct WorldAnnouncement {
    pub(crate) seed: u64,
    pub(crate) config: WorldConfig,
    pub(crate) saved_view: Option<IVec3>,
}

#[derive(Resource, Default)]
pub(crate) struct AcceptedWorld(pub(crate) Option<WorldAnnouncement>);

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct RenderReceipt;

/// Schedule camera view changes before this set so rendering uses the new subscription bounds.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderUpdate;

struct ReceiptPlugin;

impl Plugin for ReceiptPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ServerMessages>()
            .init_resource::<crate::ClientModStatus>()
            .init_resource::<life::presentation::ClientMods>()
            .init_resource::<life::pawns::ColonyView>()
            .add_systems(
                Update,
                (receive_slices, life::pawns::receive_colony_snapshot)
                    .chain()
                    .after(LocalServerDrain)
                    .in_set(LocalServerPoll)
                    .in_set(RenderReceipt),
            );
    }
}

// Connected headless clients and standalone renderers share the same ordered receipt path.
pub(crate) fn install_receipt(app: &mut App) {
    if !app.is_plugin_added::<ReceiptPlugin>() {
        app.add_plugins(ReceiptPlugin);
    }
}

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        install_receipt(app);
        app.init_resource::<RenderView>()
            .init_resource::<AcceptedWorld>()
            .init_resource::<life::LifeStore>()
            .init_resource::<life::DrawnLife>()
            .init_resource::<life::pawns::DrawnPawns>()
            .init_resource::<life::icons::world::DrawnWorldObjects>()
            .init_resource::<SliceStore>()
            .init_resource::<RenderedSlices>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .add_plugins(character::CharacterRigPlugin)
            .add_systems(Startup, life::icons::init_icon_catalog)
            .add_systems(
                Update,
                (
                    evict_slices,
                    spawn_or_update,
                    life::draw,
                    life::icons::sync_icon_slots,
                    life::icons::world::draw_world_objects,
                    life::pawns::draw_pawns,
                    apply_fade,
                )
                    .chain()
                    .after(RenderReceipt)
                    .in_set(RenderUpdate),
            );
    }
}

/// Converts between world coordinates (south-positive) and Bevy's 2D coordinates (north-positive).
/// The same transform converts in both directions.
#[must_use]
pub fn world_to_render(position: Vec2) -> Vec2 {
    Vec2::new(position.x, -position.y)
}
