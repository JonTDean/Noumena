use std::collections::BTreeSet;

use bevy_math::IVec3;
use noumena_server::{ClientMessage, ServerMessage, ServerStatus};
use noumena_sim::SimSpeed;
use noumena_world::{ChunkCoord, WorldConfig};

#[test]
fn protocol_round_trips_all_messages() {
    let config = WorldConfig::default();
    let coord = ChunkCoord(IVec3::new(1, 2, 0));
    let client = [
        ClientMessage::ViewRegion {
            min: IVec3::NEG_ONE,
            max: IVec3::ONE,
        },
        ClientMessage::SetSpeed(SimSpeed::X3),
        ClientMessage::Save("world".into()),
        ClientMessage::Load("world".into()),
        ClientMessage::NewWorld {
            seed: 17,
            config: config.clone(),
        },
        ClientMessage::DebugBreach(IVec3::new(55, 66, 10)),
    ];
    for message in client {
        let bytes = postcard::to_stdvec(&message).unwrap();
        assert_eq!(
            postcard::from_bytes::<ClientMessage>(&bytes).unwrap(),
            message
        );
    }
    let server = [
        ServerMessage::ChunkSlice {
            coord,
            level: 0,
            tiles: vec![0; 1024],
        },
        ServerMessage::SliceDelta {
            coord,
            level: 0,
            changes: vec![(31, 7)],
        },
        ServerMessage::Status(ServerStatus {
            plants: 96,
            grazers: 16,
            tick: 30,
            state_hash: 1900,
            speed: SimSpeed::Paused,
        }),
        ServerMessage::SaveResult(Ok(())),
        ServerMessage::LoadProgress {
            loaded: 2,
            total: 17,
        },
        ServerMessage::LoadResult(Err("invalid save".into())),
        ServerMessage::WorldReset {
            view: None,
            seed: 2,
            config,
            materials: vec!["mod:stone".into()],
        },
        ServerMessage::CommandRejected("command refused".into()),
    ];
    for message in server {
        let bytes = postcard::to_stdvec(&message).unwrap();
        assert_eq!(
            postcard::from_bytes::<ServerMessage>(&bytes).unwrap(),
            message
        );
    }
}

#[test]
fn clipped_view_orders_by_distance_from_its_actual_centre() {
    use super::support::{Server, config};

    let mut server = Server::new(&config());
    let messages = server.send(ClientMessage::ViewRegion {
        min: IVec3::new(31, 0, 1),
        max: IVec3::new(96, 1, 2),
    });
    let xs: Vec<_> = messages
        .into_iter()
        .filter_map(|m| match m {
            ServerMessage::ChunkSlice { coord, .. } => Some(coord.0.x),
            _ => None,
        })
        .collect();
    assert_eq!(xs, [1, 2, 0]);
}

#[test]
fn oscillating_camera_keeps_streaming_still_pending_slices() {
    use super::{
        slice_key,
        support::{Server, config},
    };

    let mut server = Server::new(&config());
    let mut delivered = BTreeSet::new();
    for min_x in [1, 2, 1, 2] {
        let messages = server.send(ClientMessage::ViewRegion {
            min: IVec3::new(min_x, 0, 0),
            max: IVec3::new(320, 320, 2),
        });
        let slices: Vec<_> = messages.iter().filter_map(slice_key).collect();
        assert!(slices.len() <= 64);
        for slice in slices {
            assert!(delivered.insert(slice), "still subscribed slice was resent");
        }
    }
    assert_eq!(delivered.len(), 200);
}

#[test]
fn moving_a_chunk_edge_preserves_pending_overlap() {
    use super::{
        slice_key,
        support::{Server, config},
    };

    let mut server = Server::new(&config());
    let mut overlapping = BTreeSet::new();
    for min_x in [0, 32, 0, 32] {
        let messages = server.send(ClientMessage::ViewRegion {
            min: IVec3::new(min_x, 0, 0),
            max: IVec3::new(min_x + 288, 320, 2),
        });
        let slices: Vec<_> = messages.iter().filter_map(slice_key).collect();
        assert!(slices.len() <= 64);
        for (coord, level) in slices {
            if (1..=8).contains(&coord.0.x) {
                assert!(overlapping.insert((coord, level)));
            }
        }
    }
    assert_eq!(overlapping.len(), 160);
}
