//! Noumena's client. It runs the server library in-process as its local server and reads
//! that server's status over a channel, the same shape a networked server will have.

pub mod camera;
mod hud;
mod local_server;
pub mod menu;
pub mod render;

use std::sync::Mutex;
use std::sync::mpsc::SendError;

use bevy::prelude::*;
use noumena_server::{ClientMessage, ServerConfig, ServerMessage, ServerStatus};

pub use hud::HudPlugin;
pub use local_server::LocalServer;
pub use menu::RemoteSession;
pub use render::life::presentation::request_mod_reload;
use render::life::presentation::{ClientMods, reload_shortcut};

/// Latest native package diagnostic or reload outcome, also displayed in the HUD.
#[derive(Resource, Default)]
pub struct ClientModStatus(pub String);

/// The most recent status the local server reported.
#[derive(Resource, Default)]
pub struct LatestServerStatus(pub Option<ServerStatus>);

/// Whether the client opens a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientMode {
    Windowed,
    /// No window or renderer; used by tests and CI.
    Headless,
}

/// The bridge to the local simulation thread.
#[derive(Resource)]
pub struct LocalServerHandle(Mutex<LocalServer>);

impl LocalServerHandle {
    pub fn send(&self, message: ClientMessage) -> Result<(), SendError<ClientMessage>> {
        match self.0.lock() {
            Ok(server) => server.send(message),
            Err(_) => Err(SendError(message)),
        }
    }
}

/// Messages received on this client update, in delivery order.
#[derive(Resource, Default)]
pub struct ServerMessages(pub Vec<ServerMessage>);

/// Systems that read `ServerMessages` can run after this set.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LocalServerPoll;

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct LocalServerDrain;

/// Builds the client and starts its local server.
pub fn build_client_app(mode: ClientMode, server: ServerConfig) -> App {
    match mode {
        ClientMode::Windowed => build_windowed_app(server, WindowedOptions::default()),
        ClientMode::Headless => {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins);
            connect_local_server(&mut app, server);
            app
        }
    }
}

#[derive(Default)]
pub struct WindowedOptions {
    pub benchmark: Option<camera::ViewBenchmark>,
    pub start_on_title: bool,
    #[cfg(feature = "dev")]
    pub breach: Option<IVec3>,
}

/// Opens a local game window, optionally configured to measure the default view.
pub fn build_windowed_app(server: ServerConfig, options: WindowedOptions) -> App {
    let mut app = App::new();
    let mut window = Window {
        title: "Noumena".into(),
        ..default()
    };
    if options.benchmark.is_some() {
        camera::benchmark::configure_window(&mut window);
    }
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }),
        HudPlugin,
    ));
    connect_local_server(&mut app, server);
    app.add_plugins((render::RenderPlugin, camera::CameraPlugin));
    if let Some(benchmark) = options.benchmark {
        camera::benchmark::install(&mut app, benchmark);
    } else {
        if options.start_on_title {
            app.insert_resource(menu::TitleState::for_phase(menu::AppPhase::Title));
        }
        app.add_plugins(menu::MenuPlugin);
    }
    #[cfg(feature = "dev")]
    if let Some(tile) = options.breach {
        app.insert_resource(camera::StartupBreach(tile));
    }
    app
}

fn connect_local_server(app: &mut App, server: ServerConfig) {
    app.insert_resource(ClientMods::configured(server.mod_paths.clone()))
        .add_systems(Update, reload_shortcut.before(LocalServerPoll))
        .insert_resource(LocalServerHandle(Mutex::new(LocalServer::spawn(server))))
        .init_resource::<LatestServerStatus>()
        .add_systems(
            Update,
            poll_local_server
                .in_set(LocalServerDrain)
                .in_set(LocalServerPoll),
        );
    render::install_receipt(app);
}

fn poll_local_server(
    handle: Res<LocalServerHandle>,
    mut latest: ResMut<LatestServerStatus>,
    mut messages: ResMut<ServerMessages>,
) {
    messages.0 = handle
        .0
        .lock()
        .map_or_else(|_| Vec::new(), |mut server| server.drain());
    if let Some(status) = messages.0.iter().rev().find_map(|m| match m {
        ServerMessage::Status(status) => Some(*status),
        _ => None,
    }) {
        latest.0 = Some(status);
    }
}
