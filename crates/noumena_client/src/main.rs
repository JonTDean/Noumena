//! `noumena-client`: opens the game window and runs a local server in-process.

use std::time::{SystemTime, UNIX_EPOCH};

use noumena_client::{ClientMode, build_client_app};
use noumena_server::ServerConfig;

fn main() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let config = ServerConfig {
        seed,
        ..ServerConfig::default()
    };
    build_client_app(ClientMode::Windowed, config).run();
}
