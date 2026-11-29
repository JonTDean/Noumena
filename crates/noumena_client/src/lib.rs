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
            app.add_plugins((
                DefaultPlugins.set(window_plugin),
                HudPlugin,
                render::RenderPlugin,
                camera::CameraPlugin,
                menu::MenuPlugin,
            ));
        }
        ClientMode::Headless => {
            app.add_plugins(MinimalPlugins);
        }
    }
    app.insert_resource(LocalServerHandle(Mutex::new(LocalServer::spawn(server))))
        .init_resource::<LatestServerStatus>()
        .init_resource::<ServerMessages>()
        .add_systems(Update, poll_local_server.in_set(LocalServerPoll));
    app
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
