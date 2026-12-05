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

#[cfg(debug_assertions)]
#[path = "render/creature/package.rs"]
mod package;

#[cfg(debug_assertions)]
#[test]
fn successful_direct_and_staged_reloads_in_one_drain_recover_the_public_baseline() {
    use noumena_client::{LocalServerHandle, ServerMessages, request_mod_reload};
    use noumena_server::{ClientMessage, ServerMessage, build_fresh_server_app};
    use noumena_sim::{SimSpeed, ecology::EcologyState};
    let mut config = ServerConfig {
        speed: SimSpeed::Paused,
        ..Default::default()
    };
    let base = build_fresh_server_app(&config).unwrap();
    let animals = base.world().resource::<EcologyState>();
    let fox = animals.animals().values().next().unwrap().position;
    let id = animals.last_id() + 1;
    let dir = tempfile::tempdir().unwrap();
    package::install(dir.path(), fox, id);
    config.mod_paths.push(dir.path().into());
    let mut client = build_client_app(ClientMode::Headless, config.clone());
    wait_for_announcement(&mut client, None);
    package::change_client(dir.path(), id);
    let content = noumena_sim::base_packages(&config.mod_paths)
        .unwrap()
        .content_identity();
    let server = client.world().resource::<LocalServerHandle>();
    server
        .send(ClientMessage::ReloadMods {
            request: noumena_server::ReloadRequestId::allocate(),
            expected_content: content,
            refresh_view: false,
        })
        .unwrap();
    request_mod_reload(client.world_mut()).unwrap();
    let barrier = dir.path().join("barrier");
    client
        .world()
        .resource::<LocalServerHandle>()
        .send(ClientMessage::Save(barrier.clone()))
        .unwrap();
    let started = Instant::now();
    while !barrier.is_file() {
        assert!(started.elapsed() < Duration::from_secs(20));
        sleep(Duration::from_millis(5));
    }
    client.update();
    assert_eq!(
        client
            .world()
            .resource::<ServerMessages>()
            .0
            .iter()
            .filter(|m| matches!(m, ServerMessage::ReloadResult { result: Ok(_), .. }))
            .count(),
        2
    );
    wait_for_announcement(&mut client, Some(content));
}

#[cfg(debug_assertions)]
fn wait_for_announcement(client: &mut bevy::app::App, expected: Option<u128>) {
    use noumena_client::ServerMessages;
    use noumena_server::ServerMessage;
    let started = Instant::now();
    loop {
        client.update();
        let messages = &client.world().resource::<ServerMessages>().0;
        if messages.iter().any(|message| match message {
            ServerMessage::WorldReset { content, .. } => expected.is_none_or(|id| id == *content),
            _ => false,
        }) {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "missing world baseline for {expected:?}"
        );
        sleep(Duration::from_millis(5));
    }
}
