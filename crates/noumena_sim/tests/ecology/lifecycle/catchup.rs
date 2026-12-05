use super::super::plants::seed;
use bevy_app::App;
use bevy_ecs::schedule::IntoScheduleConfigs;
use bevy_math::IVec3;
use bevy_time::Time;
use noumena_core::SimTick;
use noumena_save::{SaveReader, write_save_indexed};
use noumena_sim::ecology::{EcologyConfig, EcologyPlugin, EcologyState};
use noumena_sim::{SimPlugin, TickPacing, WorldPlugin, WorldReadError, run_tick};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
    base_materials, from_save_indexed, to_save,
};

#[test]
fn catchup_recomputes_the_next_ticks_cross_chunk_spread_footprint() {
    let config = EcologyConfig {
        initial_plants: 1,
        habitat_side: 64,
        plant_interval: 1.try_into().unwrap(),
        growth_ticks: 1.try_into().unwrap(),
        mature_biomass: 4.try_into().unwrap(),
        ..Default::default()
    };
    let mut app = App::new();
    app.add_plugins((
        SimPlugin {
            seed: 42,
            pacing: TickPacing::Fixed {
                ticks_per_second: 10,
            },
            max_ticks: None,
        },
        WorldPlugin {
            seed: 42,
            config: WorldConfig {
                width: 64,
                depth: 32,
                levels: 160,
                ..Default::default()
            },
        },
        EcologyPlugin,
    ));
    app.insert_resource(config);
    let generator = app.world().resource::<WorldGen>().clone();
    let registry = app.world().resource::<MaterialRegistry>().clone();
    let p = IVec3::new(31, 10, generator.surface_level(31, 10));
    let root = ChunkCoord::of(p);
    let neighbor = ChunkCoord::of(p + IVec3::X);
    let sentinel = ChunkCoord(IVec3::new(0, 0, 9));
    assert!(sentinel.0.z.abs_diff(root.0.z) > 3);
    let grass = Tile::new(
        registry.index_of("noumena.base:grass").unwrap(),
        Shape::Floor,
    );
    let mut store = ChunkStore::default();
    store.set_tile(&generator, p, grass);
    app.insert_resource(store);
    assert_eq!(seed(&mut app, 0).unwrap(), 1);
    let founder = app.world().resource::<EcologyState>().plants()[&1];
    assert_eq!(founder.position, p);
    let mut store = ChunkStore::default();
    for c in [root, neighbor, sentinel] {
        store.insert_loaded(c, Chunk::Uniform(grass));
        store.settle(c);
    }
    let data = to_save(&generator, &registry, &store, 0, 1, IVec3::ZERO).unwrap();
    let mut hashes = store.chunk_hashes();
    hashes
        .iter_mut()
        .find(|h| h.0 == neighbor.0.to_array())
        .unwrap()
        .1 ^= 1;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("catchup.nsave");
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    let loaded = from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    assert_eq!(loaded.store.payload_reads(), 0);
    // At the first completed tick the neighbor becomes cold. A public rule can
    // write terrain anywhere in its footprint, so admission must also check the
    // adjacent liquid wake halo if the neighbor is already deferred at tick one.
    let mut deferred = Some(loaded.store);
    let chill = move |world: &mut bevy_ecs::world::World| {
        if let Some(store) = deferred.take() {
            world.insert_resource(store);
        }
    };
    app.add_systems(
        noumena_sim::SimTickSchedule,
        chill.after(noumena_sim::WorldSet::Lifecycle),
    );
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_secs(1));
    app.insert_resource(time);
    app.update();
    let w = app.world();
    assert!(w.resource::<WorldReadError>().0.contains("logical hash"));
    assert_eq!(w.resource::<SimTick>().get(), 1);
    let state = w.resource::<EcologyState>();
    let survivor = state.plants()[&1];
    assert_eq!(
        (
            state.last_id(),
            survivor.last_accounted,
            survivor.age_ticks,
            survivor.biomass
        ),
        (1, 1, founder.age_ticks + 1, 3)
    );
    let store = w.resource::<ChunkStore>();
    assert_eq!(store.payload_reads(), 2);
    assert_eq!(store.pending_chunks(), 2);
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    store.prepare_chunks([sentinel]).unwrap();
    assert_eq!((store.pending_chunks(), store.payload_reads()), (1, 3));
    assert!(!run_tick(app.world_mut()));
}
