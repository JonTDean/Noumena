use super::*;
use noumena_liquid::LiquidState;
use noumena_sim::{WorldReadError, run_tick};

#[test]
fn camera_read_error_is_latched_once_and_new_world_recovers() {
    let (_dir, path) = fixture(false, true);
    let mut server = Server::new(&config());
    load(&mut server, &path);
    let tick = status(&mut server.app).tick;
    let reads = server.app.world().resource::<ChunkStore>().payload_reads();
    assert_eq!(reads, 1, "status did not touch the two cold chunks");
    let messages = server.send(ClientMessage::ViewRegion {
        min: COLD,
        max: COLD + IVec3::ONE,
    });
    assert_eq!(
        messages
            .iter()
            .filter(|m| matches!(m, ServerMessage::CommandRejected(_)))
            .count(),
        1
    );
    assert!(
        !messages
            .iter()
            .any(|m| matches!(m, ServerMessage::ChunkSlice { .. }))
    );
    assert!(server.app.world().contains_resource::<WorldReadError>());
    let followup = server.send(ClientMessage::SetSpeed(SimSpeed::X3));
    assert!(
        !followup
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
    );
    assert_eq!(status(&mut server.app).tick, tick);
    assert_eq!(status(&mut server.app).speed, SimSpeed::Paused);
    server.send(ClientMessage::NewWorld {
        seed: 9,
        config: config().world,
    });
    assert!(!server.app.world().contains_resource::<WorldReadError>());
    server.send(ClientMessage::SetSpeed(SimSpeed::X1));
    assert_eq!(status(&mut server.app).tick, 1);
}

#[test]
fn required_cold_read_aborts_each_tick_before_water_or_clock_changes() {
    let (_dir, path) = fixture(true, true);
    let mut server = Server::new(&config());
    load(&mut server, &path);
    let before = status(&mut server.app);
    let awake = server.app.world().resource::<ChunkStore>().unsettled();
    let quiet = server
        .app
        .world()
        .resource::<LiquidState>()
        .quiet_ticks
        .clone();
    run_tick(server.app.world_mut());
    assert!(server.app.world().contains_resource::<WorldReadError>());
    assert_eq!(status(&mut server.app).state_hash, before.state_hash);
    assert_eq!(status(&mut server.app).tick, before.tick);
    assert_eq!(
        server.app.world().resource::<ChunkStore>().unsettled(),
        awake
    );
    assert_eq!(
        server.app.world().resource::<LiquidState>().quiet_ticks,
        quiet
    );
    run_tick(server.app.world_mut());
    assert_eq!(status(&mut server.app).state_hash, before.state_hash);
    let (_valid, valid) = fixture(false, false);
    load(&mut server, &valid);
    assert!(!server.app.world().contains_resource::<WorldReadError>());
    server.send(ClientMessage::SetSpeed(SimSpeed::X1));
    assert_eq!(status(&mut server.app).tick, 1);
}

#[test]
fn failed_cold_validation_cannot_overwrite_a_save() {
    let (dir, path) = fixture(false, true);
    let mut server = Server::new(&config());
    load(&mut server, &path);
    let destination = dir.path().join("preserve.nsave");
    std::fs::write(&destination, b"previous save bytes").unwrap();
    server.send(ClientMessage::SetSpeed(SimSpeed::X1));
    let before = status(&mut server.app).tick;
    let messages = server.send(ClientMessage::Save(destination.clone()));
    assert!(server.app.world().contains_resource::<WorldReadError>());
    assert_eq!(status(&mut server.app).tick, before);
    assert_eq!(
        messages
            .iter()
            .filter(|m| matches!(m, ServerMessage::CommandRejected(_)))
            .count(),
        1
    );
    let followup = server.send(ClientMessage::SetSpeed(SimSpeed::X3));
    assert!(
        !followup
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
    );
    assert_eq!(status(&mut server.app).tick, before);
    assert_eq!(status(&mut server.app).speed, SimSpeed::Paused);
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::SaveResult(Err(_))))
    );
    assert_eq!(std::fs::read(destination).unwrap(), b"previous save bytes");
}

#[test]
fn cli_exits_on_late_read_error_instead_of_waiting_for_unreachable_tick() {
    let (_dir, path) = fixture(true, true);
    assert_cmd::Command::cargo_bin("noumena-server")
        .unwrap()
        .arg("--load")
        .arg(path)
        .args(["--speed", "1", "--ticks", "4", "--unlimited"])
        .timeout(std::time::Duration::from_secs(10))
        .assert()
        .failure()
        .stderr(predicates::str::contains("saved chunk"));
}

#[test]
fn destination_write_error_does_not_latch_a_world_read_failure() {
    let (dir, path) = fixture(false, false);
    let mut server = Server::new(&config());
    load(&mut server, &path);
    let messages = server.send(ClientMessage::Save(dir.path().to_owned()));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::SaveResult(Err(_))))
    );
    assert!(!server.app.world().contains_resource::<WorldReadError>());
    server.send(ClientMessage::SetSpeed(SimSpeed::X1));
    assert_eq!(status(&mut server.app).tick, 1);
}
