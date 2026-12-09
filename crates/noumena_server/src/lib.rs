//! Noumena's dedicated server. The binary runs it headless; the client embeds the same
//! library as its in-process local server, so single-player and multiplayer share one
//! code path.

pub mod health;
mod persistence;
mod protocol;
mod status;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use bevy_app::{App, AppExit, PluginsState};
use noumena_core::DEFAULT_TICKS_PER_SECOND;
use noumena_liquid::LiquidPlugin;
use noumena_sim::{SimPlugin, SimSpeed, TickPacing, WorldPlugin};
use noumena_world::WorldConfig;

#[cfg(feature = "dev")]
pub use persistence::debug_breach;
pub use persistence::{
    Reloaded, build_configured_server_app, build_fresh_server_app,
    build_fresh_server_app_with_packages, camera_tile, load_world, load_world_with_packages,
    package_materials, reload_packages, save_world,
};
pub use protocol::{
    ClientMessage, ColonySnapshot, EcologyPage, EventsSnapshot, FactionsSnapshot, Inhabitant,
    LIFE_PAGE_SIZE, LifeState, MAX_LIFE_PAGE_BYTES, MAX_SLICE_LIFE, MultiClientHub,
    ReloadRequestId, ServerMessage, SettlementSnapshot, UiExtensionDescriptor, WorldsSnapshot,
    add_multiplayer, add_protocol, attach_cli_multiplayer, embark_world, inject_event_command,
    inject_faction_command, inject_player_command, inject_settlement_command, inject_world_command,
    project_colony, project_events, project_factions, project_settlement, project_worlds,
};
pub use status::{ServerStatus, add_status_sender, add_tick_mirror, status};

/// What the server simulates and how fast.
#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub seed: u64,
    /// External package roots beside the embedded base.
    pub mod_paths: Vec<std::path::PathBuf>,
    pub startup_save: Option<std::path::PathBuf>,
    pub pacing: TickPacing,
    pub max_ticks: Option<u64>,
    pub world: WorldConfig,
    /// The speed the simulation starts at.
    pub speed: SimSpeed,
    /// Enables local debug commands (`DebugBreach`, `StepTicks`) without the `dev` feature.
    pub allow_debug_commands: bool,
}

#[derive(bevy_ecs::prelude::Resource, Clone, Copy, Debug, Default)]
pub(crate) struct DebugCommandsAllowed(pub bool);

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            seed: 0,
            mod_paths: Vec::new(),
            startup_save: None,
            pacing: TickPacing::Fixed {
                ticks_per_second: DEFAULT_TICKS_PER_SECOND,
            },
            max_ticks: None,
            world: WorldConfig::default(),
            speed: SimSpeed::X1,
            allow_debug_commands: false,
        }
    }
}

/// Builds an unseeded simulation for loading a save or explicitly initialized test scenarios.
/// Mount external packages or load the save before adding the protocol. For a new colony with
/// configured packages, use [`build_fresh_server_app`].
///
/// # Panics
/// If `config.world` is invalid; validate it first.
pub fn build_server_app(config: &ServerConfig) -> App {
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed: config.seed,
            pacing: config.pacing,
            max_ticks: config.max_ticks,
        },
        WorldPlugin {
            seed: config.seed,
            config: config.world.clone(),
        },
        LiquidPlugin,
        noumena_sim::ecology::EcologyPlugin,
    ))
    .insert_resource(persistence::PackageRoots(config.mod_paths.clone()))
    .insert_resource(config.speed)
    .insert_resource(DebugCommandsAllowed(
        config.allow_debug_commands || cfg!(feature = "dev"),
    ));
    app
}

/// How long one loop iteration should take for this pacing.
#[must_use]
pub fn frame_duration(pacing: TickPacing) -> Duration {
    match pacing {
        TickPacing::Unlimited => Duration::ZERO,
        TickPacing::Fixed { ticks_per_second } => Duration::from_secs(1) / ticks_per_second.max(1),
    }
}

/// Updates `app` until it requests exit or `stop` is set, sleeping out the rest of each
/// frame. Finishes plugin setup first, as `App::run` would.
pub fn run_until_exit(app: &mut App, frame: Duration, stop: &AtomicBool) -> AppExit {
    run_loop(app, frame, stop, false)
}

/// Standalone runs fail promptly when a simulation fault prevents further ticks.
pub fn run_until_exit_or_error(app: &mut App, frame: Duration, stop: &AtomicBool) -> AppExit {
    run_loop(app, frame, stop, true)
}

pub use run_until_exit_or_error as run_until_exit_or_read_error;

fn run_loop(app: &mut App, frame: Duration, stop: &AtomicBool, fail_on_error: bool) -> AppExit {
    while app.plugins_state() == PluginsState::Adding {
        std::thread::yield_now();
    }
    app.finish();
    app.cleanup();
    loop {
        let started = Instant::now();
        app.update();
        if fail_on_error && noumena_sim::simulation_error(app.world()).is_some() {
            return AppExit::error();
        }
        if let Some(exit) = app.should_exit() {
            return exit;
        }
        if stop.load(Ordering::Relaxed) {
            return AppExit::Success;
        }
        if let Some(rest) = frame.checked_sub(started.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}
