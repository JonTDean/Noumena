//! A manually stepped server for protocol assertions.

use std::sync::mpsc::{self, Receiver, Sender};

use bevy_app::App;
use noumena_server::{ClientMessage, ServerConfig, ServerMessage, add_protocol, build_server_app};
use noumena_sim::{SimSpeed, TickPacing};
use noumena_world::WorldConfig;

pub fn config() -> ServerConfig {
    ServerConfig {
        seed: 7,
        pacing: TickPacing::Unlimited,
        speed: SimSpeed::Paused,
        world: WorldConfig {
            width: 320,
            depth: 320,
            levels: 32,
            surface_level: 20,
            sea_level: 20,
        },
        ..ServerConfig::default()
    }
}

pub struct Server {
    pub app: App,
    pub tx: Sender<ClientMessage>,
    rx: Receiver<ServerMessage>,
}

impl Server {
    pub fn new(config: &ServerConfig) -> Self {
        let (tx, commands) = mpsc::channel();
        let (messages, rx) = mpsc::channel();
        let mut app = build_server_app(config);
        add_protocol(&mut app, commands, messages);
        Self { app, tx, rx }
    }

    pub fn update(&mut self) -> Vec<ServerMessage> {
        self.app.update();
        self.rx.try_iter().collect()
    }

    pub fn send(&mut self, message: ClientMessage) -> Vec<ServerMessage> {
        self.tx.send(message).unwrap();
        self.update()
    }
}
