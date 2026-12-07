//! Timed Load -> saved reset -> real view stream; cold reads are checked outside the timer.
use super::{PerfResult, ScenarioError};
use bevy_math::IVec3;
use noumena_server::{ClientMessage, ServerConfig, ServerMessage, add_protocol, build_server_app};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, MaterialIndex, MaterialRegistry, Shape, Tile, WorldConfig,
    WorldGen, world_hash,
};
use std::{collections::BTreeSet, sync::mpsc::Receiver, time::Instant};

const VIEW: IVec3 = IVec3::new(2048, 2064, 40);
const MIN: IVec3 = IVec3::new(62 * 32, 63 * 32, 36);
const MAX: IVec3 = IVec3::new(66 * 32, 66 * 32, 41);
const COLD: IVec3 = IVec3::new(52 * 32, 54 * 32, 40);

pub(super) fn run(seed: u64) -> Result<PerfResult, ScenarioError> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("world.nsave");
    let expected = fixture(seed, &path)?;
    let mut app = build_server_app(&ServerConfig::default());
    let (commands, rx) = std::sync::mpsc::channel();
    let (tx, messages) = std::sync::mpsc::channel();
    add_protocol(&mut app, rx, tx);
    app.finish();
    app.cleanup();
    messages.try_iter().for_each(drop);
    let started = Instant::now();
    commands.send(ClientMessage::Load(path))?;
    app.update();
    let mut reset = false;
    let mut success = false;
    for message in messages.try_iter() {
        match message {
            ServerMessage::WorldReset {
                view: Some(view), ..
            } if view == VIEW => reset = true,
            ServerMessage::LoadResult(Ok(())) => success = true,
            ServerMessage::LoadResult(Err(e)) | ServerMessage::CommandRejected(e) => {
                return Err(e.into());
            }
            _ => {}
        }
    }
    if !reset || !success {
        return Err("load did not restore its saved viewpoint".into());
    }
    commands.send(ClientMessage::ViewRegion { min: MIN, max: MAX })?;
    let (slices, tiles, markers) = receive_view(&mut app, &messages, MIN, MAX)?;
    let elapsed = started.elapsed();
    let store = app.world().resource::<ChunkStore>();
    let reads = store.payload_reads();
    let pending = store.pending_chunks();
    let actual = world_hash(
        app.world().resource::<WorldGen>(),
        app.world().resource::<MaterialRegistry>(),
        store,
    );
    if actual != expected || reads != 12 || pending != 488 || markers != 60 {
        return Err("saved view or deferred IO validation failed".into());
    }
    let mut result = PerfResult::measured("load-500-chunks", 0, elapsed);
    result.memory_bytes = Some(store.memory_bytes() as u64);
    for (key, value) in [
        ("modified_chunks", store.modified().count() as u64),
        ("logical_hash_matches", 1),
        ("view_slices", slices),
        ("slice_tiles", tiles),
        ("saved_marker_tiles", markers),
        ("payload_reads_before_pan", reads as u64),
        ("pending_before_pan", pending as u64),
    ] {
        result.details.insert(key.into(), value);
    }
    let max = COLD + IVec3::new(32, 32, 1);
    commands.send(ClientMessage::ViewRegion { min: COLD, max })?;
    let (_, _, cold_markers) = receive_view(&mut app, &messages, COLD, max)?;
    let after = app.world().resource::<ChunkStore>().payload_reads();
    if after != 13 || cold_markers != 1 {
        return Err("cold pan did not read its saved tile".into());
    }
    result
        .details
        .insert("payload_reads_after_pan".into(), after as u64);
    result
        .details
        .insert("cold_marker_tiles".into(), cold_markers);
    Ok(result)
}

fn fixture(seed: u64, path: &std::path::Path) -> Result<u64, ScenarioError> {
    let mut registry = MaterialRegistry::default();
    let generator = WorldGen::new(seed, WorldConfig::default(), &mut registry)?;
    let mut store = ChunkStore::default();
    for i in 0..500 {
        let coord = ChunkCoord(IVec3::new(i % 25 + 52, i / 25 + 54, 2));
        let mut chunk = Chunk::Uniform(Tile::new(MaterialIndex(0), Shape::Open));
        for level in 36..=40 {
            let pos = coord.origin() + IVec3::new(0, 0, level - 32);
            chunk.set(
                ChunkCoord::local_index(pos),
                Tile::new(MaterialIndex(1), Shape::Floor).with_flags(11),
            );
        }
        store.insert_loaded(coord, chunk);
        store.settle(coord);
    }
    let mut app = build_server_app(&ServerConfig {
        seed,
        speed: noumena_sim::SimSpeed::Paused,
        ..ServerConfig::default()
    });
    app.world_mut().insert_resource(generator);
    app.world_mut().insert_resource(registry);
    app.world_mut().insert_resource(store);
    let (commands, rx) = std::sync::mpsc::channel();
    let (tx, messages) = std::sync::mpsc::channel();
    add_protocol(&mut app, rx, tx);
    app.finish();
    app.cleanup();
    commands.send(ClientMessage::ViewRegion { min: MIN, max: MAX })?;
    commands.send(ClientMessage::Save(path.to_owned()))?;
    app.update();
    if !messages
        .try_iter()
        .any(|m| matches!(m, ServerMessage::SaveResult(Ok(()))))
    {
        return Err("production Save failed".into());
    }
    Ok(world_hash(
        app.world().resource::<WorldGen>(),
        app.world().resource::<MaterialRegistry>(),
        app.world().resource::<ChunkStore>(),
    ))
}

fn receive_view(
    app: &mut bevy_app::App,
    messages: &Receiver<ServerMessage>,
    min: IVec3,
    max: IVec3,
) -> Result<(u64, u64, u64), ScenarioError> {
    let expected = ((max.x - min.x) / 32 * (max.y - min.y) / 32 * (max.z - min.z)) as usize;
    let mut keys = BTreeSet::new();
    let mut count = 0;
    let mut markers = 0;
    for _ in 0..16 {
        app.update();
        for message in messages.try_iter() {
            match message {
                ServerMessage::ChunkSlice {
                    coord,
                    level,
                    tiles,
                } => {
                    if tiles.len() != 1024
                        || !(min.z..max.z).contains(&level)
                        || !(min.x / 32..max.x / 32).contains(&coord.0.x)
                        || !(min.y / 32..max.y / 32).contains(&coord.0.y)
                        || !keys.insert((coord, level))
                    {
                        return Err("invalid or duplicate loaded view slice".into());
                    }
                    count += tiles.len() as u64;
                    markers += tiles
                        .iter()
                        .filter(|&&bits| {
                            bits == Tile::new(MaterialIndex(1), Shape::Floor)
                                .with_flags(11)
                                .bits()
                        })
                        .count() as u64;
                    std::hint::black_box(tiles);
                }
                ServerMessage::CommandRejected(e) => return Err(e.into()),
                _ => {}
            }
        }
        if keys.len() == expected {
            return Ok((keys.len() as u64, count, markers));
        }
    }
    Err("loaded view did not finish streaming".into())
}
