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
