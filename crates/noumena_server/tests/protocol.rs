#[path = "scenarios/command/catalog.rs"]
mod catalog;
mod support;
#[path = "scenarios/life/transport.rs"]
mod transport;

use bevy_ecs::prelude::Mut;
use bevy_math::IVec3;
use noumena_server::{ClientMessage, ServerMessage};
use noumena_sim::SimSpeed;
use noumena_world::{ChunkCoord, ChunkStore, Shape, Tile, WorldGen};
use support::{Server, config};

#[test]
fn view_region_streams_slices() {
    std::thread::spawn(|| {
        let mut server = Server::new(&config());
        let messages = server.send(ClientMessage::ViewRegion {
            min: IVec3::new(-10, -1, 15),
            max: IVec3::new(64, 1, 17),
        });
        let mut slices: Vec<_> = messages.iter().filter_map(slice_key).collect();
        slices.sort_unstable();
        assert_eq!(
            slices,
            vec![
                (ChunkCoord(IVec3::ZERO), 15),
                (ChunkCoord(IVec3::X), 15),
                (ChunkCoord(IVec3::Z), 16),
                (ChunkCoord(IVec3::X + IVec3::Z), 16),
            ],
        );
        for message in messages {
            if let ServerMessage::ChunkSlice { tiles, .. } = message {
                assert_eq!(tiles.len(), 1024);
            }
        }
    })
    .join()
    .unwrap();
}

#[test]
fn edit_produces_delta_only_for_viewed_slices() {
    let mut server = Server::new(&config());
    server.send(view_at(IVec3::ZERO));
    edit(&mut server, IVec3::new(5, 4, 0));
    edit(&mut server, IVec3::new(5, 4, 1));
    edit(&mut server, IVec3::new(37, 4, 0));
    let deltas: Vec<_> = server
        .update()
        .into_iter()
        .filter_map(|message| match message {
            ServerMessage::SliceDelta {
                coord,
                level,
                changes,
            } => Some((coord, level, changes)),
            _ => None,
        })
        .collect();
    assert_eq!(
        deltas,
        vec![(ChunkCoord(IVec3::ZERO), 0, vec![(133, marker().bits())])]
    );
}

#[test]
fn view_jump_and_return_shows_current_state() {
    let mut server = Server::new(&config());
    let at = IVec3::new(8, 9, 18);
    server.send(view_at(at));
    server.send(view_at(at + IVec3::new(64, 0, 0)));
    edit(&mut server, at);
    assert!(
        !server
            .update()
            .iter()
            .any(|m| matches!(m, ServerMessage::SliceDelta { .. }))
    );
    let messages = server.send(view_at(at));
    assert!(messages.iter().any(
        |m| matches!(m, ServerMessage::ChunkSlice { coord, level: 18, tiles }
        if *coord == ChunkCoord(IVec3::Z) && tiles[296] == marker().bits())
    ));
}

#[test]
fn set_speed_reflected_in_status() {
    let mut server = Server::new(&config());
    let messages = server.send(ClientMessage::SetSpeed(SimSpeed::X3));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::Status(status)
        if status.speed == SimSpeed::X3 && status.tick == 1))
    );
    let messages = server.send(ClientMessage::SetSpeed(SimSpeed::Paused));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::Status(status)
        if status.speed == SimSpeed::Paused && status.tick == 1))
    );
}

#[test]
fn slice_rate_is_bounded() {
    let mut server = Server::new(&config());
    let mut messages = server.send(ClientMessage::ViewRegion {
        min: IVec3::ZERO,
        max: IVec3::new(320, 320, 1),
    });
    let first: Vec<_> = messages.iter().filter_map(slice_key).collect();
    assert_eq!(first.len(), 64);
    assert!(first[0].0.0.x == 4 || first[0].0.0.x == 5);
    assert!(first[0].0.0.y == 4 || first[0].0.0.y == 5);
    // Paused, so all generation here belongs to the protocol's full-slice budget.
    let store = server.app.world().resource::<ChunkStore>();
    let held = (0..10)
        .flat_map(|y| (0..10).map(move |x| ChunkCoord(IVec3::new(x, y, 0))))
        .filter(|&coord| store.contains(coord))
        .count();
    assert_eq!(held, 64);
    let corner = IVec3::new(1, 1, 0);
    assert!(!first.contains(&(ChunkCoord(IVec3::ZERO), 0)));
    edit(&mut server, corner);
    messages = server.update();
    assert_eq!(messages.iter().filter_map(slice_key).count(), 36);
    assert!(messages.iter().any(
        |m| matches!(m, ServerMessage::ChunkSlice { coord, level: 0, tiles }
        if *coord == ChunkCoord(IVec3::ZERO) && tiles[33] == marker().bits())
    ));
}

#[cfg(not(feature = "dev"))]
#[test]
fn production_rejects_debug_breach() {
    let mut server = Server::new(&config());
    let before = noumena_server::status(&mut server.app).unwrap();
    let messages = server.send(ClientMessage::DebugBreach(IVec3::new(160, 160, 20)));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
    );
    assert_eq!(noumena_server::status(&mut server.app).unwrap(), before);
}

fn slice_key(message: &ServerMessage) -> Option<(ChunkCoord, i32)> {
    match message {
        ServerMessage::ChunkSlice { coord, level, .. } => Some((*coord, *level)),
        _ => None,
    }
}

fn view_at(at: IVec3) -> ClientMessage {
    ClientMessage::ViewRegion {
        min: at,
        max: at + IVec3::ONE,
    }
}

fn marker() -> Tile {
    Tile::new(noumena_world::MaterialIndex(1), Shape::Open).with_flags(1)
}

fn edit(server: &mut Server, pos: IVec3) {
    server
        .app
        .world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            store.set_tile(world.resource::<WorldGen>(), pos, marker());
        });
}

#[path = "scenarios/wire.rs"]
mod wire;

#[test]
fn viewing_a_neighbour_does_not_change_liquid_wakeup() {
    let at = IVec3::new(144, 144, 8);
    let mut unseen = Server::new(&config());
    let mut viewed = Server::new(&config());
    viewed.send(view_at(at + 32 * IVec3::X));
    edit(&mut unseen, at);
    edit(&mut viewed, at);
    let awake = |server: &Server| server.app.world().resource::<ChunkStore>().unsettled();
    assert_eq!(awake(&unseen), awake(&viewed));
}

#[path = "scenarios/command/debug.rs"]
mod debug;
#[path = "scenarios/stream_budget.rs"]
mod stream_budget;

#[cfg(feature = "dev")]
#[test]
fn paused_breach_delivers_updated_hash_at_the_same_tick() {
    let mut server = Server::new(&config());
    let at = IVec3::new(160, 160, 2);
    let before = server
        .send(view_at(at))
        .into_iter()
        .find_map(|m| match m {
            ServerMessage::Status(status) => Some(status),
            _ => None,
        })
        .unwrap();
    let messages = server.send(ClientMessage::DebugBreach(at));
    let expected = noumena_server::status(&mut server.app).unwrap();
    assert_eq!(expected.tick, before.tick);
    assert_eq!(expected.speed, SimSpeed::Paused);
    assert_ne!(expected.state_hash, before.state_hash);
    assert!(messages.contains(&ServerMessage::Status(expected)));
}
