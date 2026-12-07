//! First-view generation through the production server protocol.
use super::{PerfResult, ScenarioError};
use bevy_math::IVec3;
use noumena_world::ChunkStore;
use std::time::Instant;

pub(super) fn first_view(seed: u64) -> Result<PerfResult, ScenarioError> {
    use noumena_server::{
        ClientMessage, ServerConfig, ServerMessage, add_protocol, build_server_app,
    };
    let started = Instant::now();
    let mut app = build_server_app(&ServerConfig {
        seed,
        pacing: noumena_sim::TickPacing::Unlimited,
        ..ServerConfig::default()
    });
    let (commands, rx) = std::sync::mpsc::channel();
    let (tx, messages) = std::sync::mpsc::channel();
    add_protocol(&mut app, rx, tx);
    commands.send(ClientMessage::ViewRegion {
        min: IVec3::new(62 * 32, 63 * 32, 36),
        max: IVec3::new(66 * 32, 66 * 32, 41),
    })?;
    app.finish();
    app.cleanup();
    let mut slices = std::collections::BTreeSet::new();
    let mut tile_count = 0;
    for _ in 0..8 {
        app.update();
        for message in messages.try_iter() {
            if let ServerMessage::ChunkSlice {
                coord,
                level,
                tiles,
            } = message
            {
                if tiles.len() != 1024
                    || !(36..=40).contains(&level)
                    || !(62..66).contains(&coord.0.x)
                    || !(63..66).contains(&coord.0.y)
                    || !slices.insert((coord, level))
                {
                    return Err("invalid or duplicate first-view slice".into());
                }
                tile_count += tiles.len() as u64;
                std::hint::black_box(tiles);
            }
        }
        if slices.len() == 60 {
            break;
        }
    }
    if slices.len() != 60 {
        return Err("first view did not finish streaming".into());
    }
    let mut result = PerfResult::measured("new-world-first-view", 0, started.elapsed());
    result.memory_bytes = Some(app.world().resource::<ChunkStore>().memory_bytes() as u64);
    result
        .details
        .insert("view_slices".into(), slices.len() as u64);
    result.details.insert("slice_tiles".into(), tile_count);
    Ok(result)
}
