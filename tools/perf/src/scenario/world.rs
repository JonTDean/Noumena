//! First view generation and a conservative full-load measurement of 500 modified chunks.
use super::{PerfResult, ScenarioError};
use bevy_math::IVec3;
use noumena_save::{SaveReader, write_save};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, MaterialIndex, MaterialRegistry, Shape, Tile, WorldConfig,
    WorldGen, base_materials, from_save, to_save, world_hash,
};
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

pub(super) fn load(seed: u64) -> Result<PerfResult, ScenarioError> {
    let mut registry = MaterialRegistry::default();
    let generator = WorldGen::new(seed, WorldConfig::default(), &mut registry)?;
    let mut store = ChunkStore::default();
    for i in 0..500 {
        let coord = ChunkCoord(IVec3::new(i % 25 + 40, i / 25 + 40, 2));
        let mut chunk = Chunk::Uniform(Tile::new(MaterialIndex(0), Shape::Open));
        chunk.set(
            (i as usize * 31) % noumena_world::CHUNK_TILES,
            Tile::new(MaterialIndex(1), Shape::Solid),
        );
        store.insert_loaded(coord, chunk);
        store.settle(coord);
    }
    let expected = world_hash(&generator, &registry, &store);
    let data = to_save(
        &generator,
        &registry,
        &store,
        600,
        1,
        IVec3::new(2048, 2048, 40),
    )?;
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("world.nsave");
    write_save(&path, &data)?;
    let started = Instant::now();
    let mut reader = SaveReader::open(&path)?;
    let loaded = from_save(&mut reader, &base_materials())?;
    let actual = world_hash(&loaded.world_gen, &loaded.registry, &loaded.store);
    if actual != expected {
        return Err("loaded world hash differs".into());
    }
    let mut result = PerfResult::measured("load-500-chunks", 0, started.elapsed());
    result.memory_bytes = Some(loaded.store.memory_bytes() as u64);
    result.details.insert(
        "modified_chunks".into(),
        loaded.store.modified().count() as u64,
    );
    result.details.insert("logical_hash_matches".into(), 1);
    Ok(result)
}
