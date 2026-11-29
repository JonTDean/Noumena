use super::*;
use noumena_liquid::LiquidState;
use noumena_sim::{TickPacing, WorldReadError};

#[test]
fn a_later_catchup_tick_fails_before_mutation_and_lifecycle_keeps_cold_metadata() {
    let cold = IVec3::new(272, 240, 40); // Three chunks beyond the initially awake source.
    let (_bad, bad) = fixture_at(true, true, cold);
    let (_good, good) = fixture_at(true, false, cold);
    let mut reference = Server::new(&config());
    load(&mut reference, &good);
    reference.send(ClientMessage::SetSpeed(SimSpeed::X1));
    assert_eq!(status(&mut reference.app).tick, 1);
    assert_eq!(
        reference
            .app
            .world()
            .resource::<ChunkStore>()
            .pending_chunks(),
        1,
        "lifecycle must not read the third chunk after the edge transfer"
    );
    let mut setup = config();
    setup.pacing = TickPacing::Fixed {
        ticks_per_second: 60,
    };
    let mut server = Server::new(&setup);
    server
        .app
        .insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ));
    load(&mut server, &bad);
    server.send(ClientMessage::SetSpeed(SimSpeed::X3));
    assert_eq!(
        status(&mut server.app).tick,
        1,
        "stop before the second of18 due ticks"
    );
    assert!(server.app.world().contains_resource::<WorldReadError>());
    assert_eq!(
        status(&mut server.app).state_hash,
        status(&mut reference.app).state_hash
    );
    assert_eq!(
        server.app.world().resource::<ChunkStore>().unsettled(),
        reference.app.world().resource::<ChunkStore>().unsettled()
    );
    assert_eq!(
        server.app.world().resource::<LiquidState>().quiet_ticks,
        reference.app.world().resource::<LiquidState>().quiet_ticks
    );
}

#[cfg(feature = "dev")]
#[test]
fn a_cross_chunk_breach_is_atomic_when_a_cold_neighbor_is_damaged() {
    let (_dir, path) = fixture(false, true);
    let mut server = Server::new(&config());
    load(&mut server, &path);
    let before = status(&mut server.app);
    let awake = server.app.world().resource::<ChunkStore>().unsettled();
    let messages = server.send(ClientMessage::DebugBreach(IVec3::new(224, 240, 40)));
    assert_eq!(
        messages
            .iter()
            .filter(|m| matches!(m, ServerMessage::CommandRejected(_)))
            .count(),
        1
    );
    assert!(server.app.world().contains_resource::<WorldReadError>());
    assert_eq!(status(&mut server.app).state_hash, before.state_hash);
    assert_eq!(
        server.app.world().resource::<ChunkStore>().unsettled(),
        awake
    );
}

#[test]
fn exhausted_clock_rejects_direct_and_driven_ticks_and_round_trips() {
    use bevy_ecs::prelude::{IntoScheduleConfigs, ResMut, Resource};
    use noumena_core::SimTick;
    use noumena_sim::{SimTickSchedule, run_tick};
    #[derive(Default, Resource)]
    struct Steps(u32);
    let mut server = Server::new(&config());
    server
        .app
        .init_resource::<Steps>()
        .add_systems(
            SimTickSchedule,
            (|mut steps: ResMut<Steps>| steps.0 += 1).after(noumena_sim::WorldSet::Lifecycle),
        )
        .insert_resource(SimTick(u64::MAX - 1));
    assert!(run_tick(server.app.world_mut()));
    let last = status(&mut server.app);
    assert_eq!(last.tick, u64::MAX);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("terminal.nsave");
    noumena_server::save_world(server.app.world_mut(), &path, IVec3::ZERO).unwrap();
    noumena_server::load_world(server.app.world_mut(), &path).unwrap();
    assert_eq!(last, status(&mut server.app));
    server.app.insert_resource(SimSpeed::X3);
    assert!(!run_tick(server.app.world_mut()));
    assert!(
        server
            .app
            .world()
            .contains_resource::<noumena_sim::ClockExhausted>()
    );
    assert_eq!(last, status(&mut server.app));
    assert_eq!(server.app.world().resource::<Steps>().0, 1);
    // Attempt pacing from a fresh terminal save, independently of the direct fault.
    noumena_server::load_world(server.app.world_mut(), &path).unwrap();
    let messages = server.send(ClientMessage::SetSpeed(SimSpeed::X1));
    assert!(
        messages.iter().any(
            |m| matches!(m, ServerMessage::CommandRejected(e) if e.contains("clock exhausted"))
        )
    );
    assert!(messages.contains(&ServerMessage::Status(last)));
    assert_eq!(last, status(&mut server.app));
    assert_eq!(server.app.world().resource::<Steps>().0, 1);
    assert_cmd::Command::cargo_bin("noumena-server")
        .unwrap()
        .arg("--load")
        .arg(path)
        .args(["--speed", "1", "--unlimited"])
        .timeout(std::time::Duration::from_secs(10))
        .assert()
        .failure()
        .stderr(predicates::str::contains("clock exhausted"));
}
