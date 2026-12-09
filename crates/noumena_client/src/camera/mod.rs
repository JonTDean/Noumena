//! Tile-space camera and view subscription.

pub(crate) mod benchmark;
mod input;
pub mod view;

pub use benchmark::ViewBenchmark;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use noumena_server::ClientMessage;
use noumena_world::{WorldConfig, default_view_anchor};

use crate::LocalServerHandle;
use crate::render::{
    AcceptedWorld, RenderReceipt, RenderUpdate, RenderView, fade::FADE_LEVELS, world_to_render,
};
use view::{DEFAULT_ZOOM, clamp_level, projection_scale, view_region};

pub struct CameraPlugin;

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CameraUpdate;

#[derive(Component)]
pub(crate) struct WorldCamera;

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
        let anchor = saved.unwrap_or_else(|| default_view_anchor(config));
        self.seed = Some(seed);
        self.config = config.clone();
        self.center = self.clamp_center(anchor.xy().as_vec2());
        self.level = clamp_level(anchor.z, config.levels);
        self.zoom = DEFAULT_ZOOM;
        self.sent = None;
    }

    pub(crate) fn center_tile(&self) -> IVec3 {
        self.center.floor().as_ivec2().extend(self.level)
    }

    pub(crate) fn apply_diorama_view(&mut self, pos: IVec3, zoom: f32) {
        self.center = self.clamp_center(pos.xy().as_vec2());
        self.level = clamp_level(pos.z, self.config.levels);
        self.zoom = zoom;
    }

    pub(crate) fn focus_tile(&mut self, pos: IVec3) {
        self.center = self.clamp_center(pos.xy().as_vec2());
        self.level = clamp_level(pos.z, self.config.levels);
    }

    pub(crate) fn drift_diorama(&mut self, delta: Vec2) {
        let next = self.center + delta;
        self.center = self.clamp_center(next);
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
                (
                    apply_reset,
                    apply_debug_requests,
                    input::navigate,
                    input::change_speed,
                    sync_view,
                )
                    .chain()
                    .after(RenderReceipt)
                    .before(RenderUpdate)
                    .in_set(CameraUpdate),
            )
            .add_systems(
                Update,
                input::breach.after(RenderReceipt).before(CameraUpdate),
            );
        #[cfg(feature = "dev")]
        app.add_systems(Update, send_startup_breach.after(CameraUpdate));
    }
}

fn apply_reset(accepted: Res<AcceptedWorld>, mut state: ResMut<CameraState>) {
    if accepted.is_changed()
        && let Some(world) = &accepted.0
    {
        state.reset(world.seed, &world.config, world.saved_view);
    }
}

fn apply_debug_requests(
    mut state: ResMut<CameraState>,
    accepted: Res<AcceptedWorld>,
    mut debug: Option<ResMut<crate::menu::debug::DebugState>>,
) {
    let Some(debug) = debug.as_deref_mut() else {
        return;
    };
    if state.seed.is_none() {
        return;
    }
    if debug.pending_level_delta != 0 {
        let delta = std::mem::take(&mut debug.pending_level_delta);
        state.level = clamp_level(state.level.saturating_add(delta), state.config.levels);
    }
    if std::mem::take(&mut debug.pending_zoom_reset) {
        state.zoom = DEFAULT_ZOOM;
    }
    if std::mem::take(&mut debug.pending_focus_habitat)
        && let Some(world) = &accepted.0
    {
        let anchor = world
            .saved_view
            .unwrap_or_else(|| default_view_anchor(&state.config));
        state.center = state.clamp_center(anchor.xy().as_vec2());
        state.level = clamp_level(anchor.z, state.config.levels);
    }
    if let Some(pos) = debug.pending_jump.take() {
        state.center = state.clamp_center(pos.xy().as_vec2());
        state.level = clamp_level(pos.z, state.config.levels);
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
