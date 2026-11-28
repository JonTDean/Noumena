//! Noumena's client. It runs the server library in-process as its local server and reads
//! that server's status over a channel, the same shape a networked server will have.

mod hud;
mod local_server;

use std::sync::Mutex;

use bevy::prelude::*;
use noumena_server::{ServerConfig, ServerStatus};

pub use hud::HudPlugin;
pub use local_server::LocalServer;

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

#[derive(Resource)]
struct LocalServerHandle(Mutex<LocalServer>);

/// Builds the client and starts its local server.
pub fn build_client_app(mode: ClientMode, server: ServerConfig) -> App {
    let mut app = App::new();
    match mode {
        ClientMode::Windowed => {
            let window = Window {
                title: "Noumena".into(),
                ..default()
            };
            let window_plugin = WindowPlugin {
                primary_window: Some(window),
                ..default()
            };
            app.add_plugins((DefaultPlugins.set(window_plugin), HudPlugin));
        }
        ClientMode::Headless => {
            app.add_plugins(MinimalPlugins);
        }
    }
    app.insert_resource(LocalServerHandle(Mutex::new(LocalServer::spawn(server))))
        .init_resource::<LatestServerStatus>()
        .add_systems(Update, poll_local_server);
    app
}

fn poll_local_server(handle: Res<LocalServerHandle>, mut latest: ResMut<LatestServerStatus>) {
    let Ok(mut server) = handle.0.lock() else {
        return;
    };
    if let Some(status) = server.latest_status() {
        latest.0 = Some(status);
    }
}
