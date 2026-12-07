use super::plants::{garden, seed};
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_save::{SaveReader, write_save_indexed};
use noumena_sim::ecology::{EcologyConfig, EcologyState};
use noumena_sim::{
    SimSpeed, SimTickSchedule, WorldReadError, WorldSet, run_tick, world_state_hash,
};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, MaterialRegistry, Tile, WorldGen, base_materials,
    from_save_indexed, to_save,
};

#[derive(Resource, Default)]
struct LiquidPasses(u64);

#[test]
fn required_cold_soil_fails_before_ecology_clock_and_liquids() {
    let mut app = garden(EcologyConfig {
        initial_plants: 1,
        plant_interval: 1.try_into().unwrap(),
        ..Default::default()
    });
    seed(&mut app, 0).unwrap();
    let w = app.world_mut();
    let p = w.resource::<EcologyState>().plants()[&1].position;
    let required = ChunkCoord::of(p);
    let sentinel = ChunkCoord(IVec3::new(0, 0, 3));
    assert_ne!(required, sentinel);
    let mut store = ChunkStore::default();
    for c in [required, sentinel] {
        store.insert_loaded(c, Chunk::Uniform(Tile::default()));
        store.settle(c);
    }
    let data = to_save(
        w.resource::<WorldGen>(),
        w.resource::<MaterialRegistry>(),
        &store,
        0,
        1,
        IVec3::ZERO,
    )
    .unwrap();
    let mut hashes = store.chunk_hashes();
    hashes
        .iter_mut()
        .find(|h| h.0 == required.0.to_array())
        .unwrap()
        .1 ^= 1;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cold.nsave");
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    let loaded = from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    app.insert_resource(loaded.store)
        .init_resource::<LiquidPasses>()
        .add_systems(
            SimTickSchedule,
            (|mut passes: ResMut<LiquidPasses>| passes.0 += 1).in_set(WorldSet::Liquids),
        );
    assert!(app.world().resource::<ChunkStore>().unsettled().is_empty());
    assert_eq!(app.world().resource::<ChunkStore>().pending_chunks(), 2);
    assert_eq!(app.world().resource::<ChunkStore>().payload_reads(), 0);
    noumena_sim::world::modding::session::ensure_base(app.world_mut()).unwrap();
    let initial = world_state_hash(app.world_mut());
    assert!(!run_tick(app.world_mut()));
    assert_eq!(world_state_hash(app.world_mut()), initial);
    assert!(
        app.world()
            .resource::<WorldReadError>()
            .0
            .contains("logical hash")
    );
    assert_eq!(app.world().resource::<SimTick>().get(), 0);
    assert_eq!(app.world().resource::<LiquidPasses>().0, 0);
    assert_eq!(*app.world().resource::<SimSpeed>(), SimSpeed::Paused);
    let store = app.world().resource::<ChunkStore>();
    assert_eq!((store.pending_chunks(), store.payload_reads()), (2, 1));
    assert!(store.unsettled().is_empty());
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    store.prepare_chunks([sentinel]).unwrap();
    assert_eq!((store.pending_chunks(), store.payload_reads()), (1, 2));
}
