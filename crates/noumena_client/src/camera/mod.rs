//! Tile-space camera and view subscription.

pub(crate) mod benchmark;
mod input;
pub mod view;

pub use benchmark::ViewBenchmark;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use noumena_server::ClientMessage;
use noumena_world::{CHUNK_SIZE_XY, WorldConfig};

use crate::LocalServerHandle;
use crate::render::{
    AcceptedWorld, RenderReceipt, RenderUpdate, RenderView, fade::FADE_LEVELS, world_to_render,
};
use view::{DEFAULT_ZOOM, clamp_level, projection_scale, view_region};

pub struct CameraPlugin;

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CameraUpdate;

#[derive(Component)]
struct WorldCamera;

#[derive(Resource, Default)]
pub(crate) struct CameraState {
    pub(crate) seed: Option<u64>,
    level: i32,
    center: Vec2,
    zoom: f32,
    config: WorldConfig,
    sent: Option<(IVec3, IVec3)>,
}

impl CameraState {
    fn reset(&mut self, seed: u64, config: &WorldConfig, saved: Option<IVec3>) {
        let midpoint = IVec3::new(
            (config.width / 2) as i32,
            (config.depth / 2) as i32 + CHUNK_SIZE_XY / 2,
            config.surface_level as i32,
        );
        let anchor = saved.unwrap_or(midpoint);
        self.seed = Some(seed);
        self.config = config.clone();
        self.center = self.clamp_center(anchor.xy().as_vec2());
        self.level = clamp_level(anchor.z, config.levels);
        self.zoom = DEFAULT_ZOOM;
        self.sent = None;
    }

    fn clamp_center(&self, center: Vec2) -> Vec2 {
        let last_tile = Vec2::new(
            (self.config.width - 1) as f32,
            (self.config.depth - 1) as f32,
        );
        center.clamp(Vec2::ZERO, last_tile)
    }
}

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraState>()
            .add_systems(Startup, |mut commands: Commands| {
                commands.spawn((Camera2d, WorldCamera));
            })
            .add_systems(
                Update,
                (apply_reset, input::navigate, input::change_speed, sync_view)
                    .chain()
                    .after(RenderReceipt)
                    .before(RenderUpdate)
                    .in_set(CameraUpdate),
            );
        #[cfg(feature = "dev")]
        app.add_systems(
            Update,
            (
                input::breach.after(RenderReceipt).before(CameraUpdate),
                send_startup_breach.after(CameraUpdate),
            ),
        );
    }
}

fn apply_reset(accepted: Res<AcceptedWorld>, mut state: ResMut<CameraState>) {
    if accepted.is_changed()
        && let Some(world) = &accepted.0
    {
        state.reset(world.seed, &world.config, world.saved_view);
    }
}

fn sync_view(
    mut state: ResMut<CameraState>,
    camera: Single<(&mut Transform, &mut Projection), With<WorldCamera>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut render_view: ResMut<RenderView>,
    server: Res<LocalServerHandle>,
) {
    if state.seed.is_none() || !window.size().cmpgt(Vec2::ZERO).all() {
        return;
    }
    let (mut transform, mut projection) = camera.into_inner();
    let position = world_to_render(state.center).extend(transform.translation.z);
    if transform.translation != position {
        transform.translation = position;
    }
    let scale = projection_scale(state.zoom);
    if matches!(&*projection, Projection::Orthographic(ortho) if ortho.scale != scale)
        && let Projection::Orthographic(ortho) = &mut *projection
    {
        ortho.scale = scale;
    }
    let bounds @ (min, max) = view_region(
        state.center,
        state.zoom,
        window.size(),
        state.level,
        FADE_LEVELS,
    );
    if state.sent != Some(bounds) {
        state.sent = Some(bounds);
        render_view.set_if_neq(RenderView {
            min: min.xy(),
            max: max.xy(),
            level: state.level,
        });
        if server.send(ClientMessage::ViewRegion { min, max }).is_err() {
            warn!("The local server disconnected before receiving the camera view.");
        }
    }
}

#[cfg(feature = "dev")]
#[derive(Resource)]
pub(crate) struct StartupBreach(pub(crate) IVec3);

#[cfg(feature = "dev")]
fn send_startup_breach(
    mut commands: Commands,
    state: Res<CameraState>,
    server: Res<LocalServerHandle>,
    breach: Option<Res<StartupBreach>>,
) {
    if state.sent.is_some()
        && let Some(breach) = breach
    {
        if server.send(ClientMessage::DebugBreach(breach.0)).is_err() {
            warn!("The local server disconnected before receiving the startup breach.");
        }
        commands.remove_resource::<StartupBreach>();
    }
}
