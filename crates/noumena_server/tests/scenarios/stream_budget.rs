use std::collections::BTreeSet;

use bevy_ecs::prelude::Mut;
use bevy_math::IVec3;
use noumena_server::{ClientMessage, ServerMessage};
use noumena_world::{Chunk, ChunkCoord, ChunkStore, WorldGen};

use super::marker;
use super::support::{Server, config};

#[test]
fn dirty_discovery_respects_the_budget_even_offscreen() {
    let mut server = Server::new(&config());
    server.send(ClientMessage::ViewRegion {
        min: IVec3::ZERO,
        max: IVec3::new(160, 32, 16),
    });
    server.update();

    let coords: Vec<_> = (0..10).map(|x| ChunkCoord(IVec3::new(x, 0, 0))).collect();
    for &coord in &coords {
        server
            .app
            .world_mut()
            .resource_mut::<ChunkStore>()
            .insert_loaded(coord, Chunk::Uniform(marker()));
    }
    let pending = |server: &Server| {
        let store = server.app.world().resource::<ChunkStore>();
        coords
            .iter()
            .map(|&coord| store.dirty_levels(coord).count_ones())
            .sum::<u32>()
    };

    let mut previous = pending(&server);
    assert_eq!(previous, 160);
    let mut delivered = BTreeSet::new();
    for expected_remaining in [96, 32, 0] {
        let messages = server.update();
        let remaining = pending(&server);
        assert_eq!(
            remaining, expected_remaining,
            "dirty work done in this update"
        );
        assert!(previous - remaining <= 64);
        previous = remaining;
        for message in messages {
            if let ServerMessage::SliceDelta { coord, level, .. } = message {
                assert!(coord.0.x < 5, "offscreen slice leaked");
                assert!(delivered.insert((coord, level)));
            }
        }
    }
    assert_eq!(
        delivered.len(),
        80,
        "all visible dirty levels were delivered"
    );
}

#[test]
fn frequent_lower_coordinate_edits_do_not_starve_pending_delta() {
    let mut server = Server::new(&config());
    server.send(ClientMessage::ViewRegion {
        min: IVec3::ZERO,
        max: IVec3::new(320, 320, 1),
    });
    server.update();
    let edit = |server: &mut Server, count, flags| {
        server
            .app
            .world_mut()
            .resource_scope(|world, mut store: Mut<ChunkStore>| {
                let generator = world.resource::<WorldGen>();
                for n in 0..count {
                    let at = IVec3::new(1 + (n % 10) * 32, 1 + (n / 10) * 32, 0);
                    store.set_tile(generator, at, marker().with_flags(flags));
                }
            });
    };
    let last = ChunkCoord(IVec3::new(4, 6, 0));
    let has_last = |messages: Vec<ServerMessage>| {
        messages.into_iter().any(
            |m| matches!(m, ServerMessage::SliceDelta { coord, level: 0, .. } if coord == last),
        )
    };

    edit(&mut server, 65, 1);
    let mut delivered = has_last(server.update());
    for flags in 2..=3 {
        edit(&mut server, 64, flags);
        delivered |= has_last(server.update());
    }
    assert!(
        delivered,
        "the older highest-coordinate edit never reached the client"
    );
}

#[test]
fn requested_tiers_cover_unsent_slices_and_clear_on_an_empty_request() {
    use noumena_sim::{ViewChunks, ecology::RequestedView};
    let mut server = Server::new(&config());
    server.send(ClientMessage::ViewRegion {
        min: IVec3::MIN,
        max: IVec3::new(320, 320, 1),
    });
    let w = server.app.world();
    assert_eq!(w.resource::<ViewChunks>().0.len(), 64);
    assert!(
        !w.resource::<ViewChunks>()
            .0
            .contains(&ChunkCoord(IVec3::ZERO))
    );
    let requested = *w.resource::<RequestedView>();
    assert_eq!(
        requested.bounds(),
        Some((ChunkCoord(IVec3::ZERO), ChunkCoord(IVec3::new(9, 9, 0))))
    );
    assert!(requested.active(ChunkCoord(IVec3::ZERO)));
    server.update();
    assert_eq!(*server.app.world().resource::<RequestedView>(), requested);
    server.send(ClientMessage::ViewRegion {
        min: IVec3::ONE,
        max: IVec3::ZERO,
    });
    assert_eq!(
        *server.app.world().resource::<RequestedView>(),
        RequestedView::default()
    );
}
