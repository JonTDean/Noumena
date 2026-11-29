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

#[test]
fn local_server_bridges_requests_and_keeps_slices_when_polling_status() {
    use bevy::math::IVec3;
    use noumena_client::LocalServer;
    use noumena_server::{ClientMessage, ServerMessage};

    let server = &mut LocalServer::spawn(ServerConfig::default());
    server
        .send(ClientMessage::ViewRegion {
            min: IVec3::ZERO,
            max: IVec3::ONE,
        })
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let status = server.latest_status();
        if server
            .drain()
            .iter()
            .any(|m| matches!(m, ServerMessage::ChunkSlice { level: 0, .. }))
        {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "no view response; last status: {status:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn embedded_fresh_start_saves_the_founding_populations() {
    use noumena_server::{ClientMessage, ServerMessage, build_server_app, load_world};
    use noumena_sim::{SimSpeed, ecology::EcologyState};

    let config = ServerConfig {
        speed: SimSpeed::Paused,
        ..Default::default()
    };
    let mut server = LocalServer::spawn(config.clone());
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("founders");
    server.send(ClientMessage::Save(save.clone())).unwrap();
    let limit = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(result) = server.drain().into_iter().find_map(|m| match m {
            ServerMessage::SaveResult(result) => Some(result),
            _ => None,
        }) {
            result.unwrap();
            break;
        }
        assert!(
            Instant::now() < limit,
            "embedded server did not confirm its save"
        );
        sleep(Duration::from_millis(5));
    }
    let mut loaded = build_server_app(&config);
    load_world(loaded.world_mut(), &save).unwrap();
    assert_eq!(
        loaded
            .world()
            .resource::<EcologyState>()
            .population_counts(),
        (96, 16)
    );
}
