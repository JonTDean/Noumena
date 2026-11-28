use std::thread::sleep;
use std::time::{Duration, Instant};

use noumena_client::{ClientMode, LatestServerStatus, LocalServer, build_client_app};
use noumena_server::ServerConfig;

#[test]
fn headless_client_receives_server_status() {
    let mut app = build_client_app(ClientMode::Headless, ServerConfig::default());
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut tick = 0;
    while Instant::now() < deadline && tick < 10 {
        app.update();
        tick = app
            .world()
            .resource::<LatestServerStatus>()
            .0
            .map_or(0, |s| s.tick);
        sleep(Duration::from_millis(10));
    }
    assert!(tick >= 10, "local server status tick was {tick} after 5 s");
}

#[test]
fn shutdown_stops_local_server_within_two_seconds() {
    let server = LocalServer::spawn(ServerConfig::default());
    sleep(Duration::from_millis(100));
    let started = Instant::now();
    assert!(server.shutdown().is_ok());
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "took {:?}",
        started.elapsed()
    );
}

#[test]
fn dropping_client_app_stops_local_server() {
    let mut app = build_client_app(ClientMode::Headless, ServerConfig::default());
    app.update();
    let started = Instant::now();
    drop(app);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "took {:?}",
        started.elapsed()
    );
}
