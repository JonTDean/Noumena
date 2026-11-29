use std::sync::mpsc::channel;

use bevy_math::IVec3;
use noumena_server::{ClientMessage, ServerConfig, ServerMessage, add_protocol, build_server_app};
use noumena_sim::SimSpeed;
use noumena_world::{ChunkCoord, WorldConfig};

#[test]
fn nearest_slices_stream_in_bounded_batches() {
    let config = ServerConfig {
        speed: SimSpeed::Paused,
        world: WorldConfig {
            width: 320,
            depth: 320,
            ..WorldConfig::default()
        },
        ..ServerConfig::default()
    };
    let (commands, rx) = channel();
    let (tx, replies) = channel();
    let mut app = build_server_app(&config);
    add_protocol(&mut app, rx, tx);
    commands
        .send(ClientMessage::ViewRegion {
            min: IVec3::ZERO,
            max: IVec3::new(320, 320, 1),
        })
        .unwrap();
    let slices = || {
        replies
            .try_iter()
            .filter_map(|m| match m {
                ServerMessage::ChunkSlice { coord, .. } => Some(coord),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    app.update();
    let batch = slices();
    assert_eq!(batch.len(), 64);
    assert_eq!(batch[0], ChunkCoord(IVec3::new(4, 4, 0)));
    app.update();
    assert_eq!(slices().len(), 36);
}
