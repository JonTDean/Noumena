use bevy_app::App;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_liquid::{LiquidPlugin, LiquidState};
use noumena_sim::ecology::{EcologyConfig, EcologyPlugin, EcologyState, SeedPlan, seed_habitat};
use noumena_sim::{
    SimPlugin, SimSpeed, TickPacing, ViewChunks, WorldPlugin, WorldReadError, run_tick,
};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
};

fn garden() -> App {
    let mut app = App::new();
    app.add_plugins((
        SimPlugin {
            seed: 42,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        WorldPlugin {
            seed: 42,
            config: WorldConfig {
                width: 512,
                depth: 32,
                ..Default::default()
            },
        },
        EcologyPlugin,
        LiquidPlugin,
    ));
    let config = EcologyConfig {
        initial_plants: 1,
        habitat_side: 4,
        plant_interval: 1.try_into().unwrap(),
        ..Default::default()
    };
    let w = app.world();
    let generator = w.resource::<WorldGen>();
    let registry = w.resource::<MaterialRegistry>();
    let mut store = ChunkStore::default();
    let grass = Tile::new(
        registry.index_of("noumena.base:grass").unwrap(),
        Shape::Floor,
    );
    for c in SeedPlan::new(generator, 4).unwrap().required_chunks() {
        store.insert_loaded(c, Chunk::Uniform(grass));
        store.settle(c);
    }
    let mut state = EcologyState::default();
    assert_eq!(
        seed_habitat(generator, &mut store, registry, &config, &mut state, 0)
            .unwrap()
            .placed,
        1
    );
    app.insert_resource(config)
        .insert_resource(store)
        .insert_resource(state);
    app
}

fn assert_blocked(app: &mut App) {
    let founder = app.world().resource::<EcologyState>().plants()[&1];
    let awake = app.world().resource::<ChunkStore>().unsettled();
    let quiet = app.world().resource::<LiquidState>().clone();
    assert_eq!(founder.next_update, 1);
    assert!(!run_tick(app.world_mut()));
    let w = app.world();
    assert!(!w.resource::<WorldReadError>().0.is_empty());
    assert_eq!(*w.resource::<SimSpeed>(), SimSpeed::Paused);
    assert_eq!(w.resource::<SimTick>().get(), 0);
    let state = w.resource::<EcologyState>();
    assert_eq!((state.plants()[&1], state.last_id()), (founder, 1));
    assert_eq!(*w.resource::<LiquidState>(), quiet);
    assert_eq!(w.resource::<ChunkStore>().unsettled(), awake);
}

const BAD: ChunkCoord = ChunkCoord(IVec3::new(2, 0, 2));

#[test]
fn corrupt_awake_input_fails_before_the_real_plant_and_liquid_stages() {
    let mut app = garden();
    app.world_mut()
        .resource_mut::<ChunkStore>()
        .insert_loaded(BAD, Chunk::Compressed(vec![0xff]));
    app.world_mut()
        .resource_mut::<LiquidState>()
        .quiet_ticks
        .insert(BAD, 3);
    assert_blocked(&mut app);
}

#[test]
fn corrupt_settled_input_in_the_view_margin_fails_before_either_stage() {
    let mut app = garden();
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    store.insert_loaded(BAD, Chunk::Compressed(vec![0xff]));
    store.settle(BAD);
    app.world_mut()
        .resource_mut::<ViewChunks>()
        .0
        .insert(ChunkCoord(BAD.0 + IVec3::X));
    assert_blocked(&mut app);
}

#[test]
fn an_unrelated_settled_compressed_replacement_stays_cold() {
    let mut app = garden();
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    store.insert_loaded(BAD, Chunk::Compressed(vec![0xff]));
    store.settle(BAD);
    let sentinel = ChunkCoord(IVec3::new(14, 0, 0));
    assert!(run_tick(app.world_mut()));
    let store = app.world().resource::<ChunkStore>();
    assert!(
        store
            .modified()
            .any(|(c, chunk)| c == BAD && matches!(chunk, Chunk::Compressed(_)))
    );
    assert!(!store.contains(sentinel));
    assert_eq!(
        app.world().resource::<EcologyState>().plants()[&1].last_accounted,
        1
    );
}

#[test]
fn liquid_writes_can_activate_a_compressed_chunk_three_faces_from_the_source() {
    let mut app = garden();
    let generator = app.world().resource::<WorldGen>().clone();
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    let from = IVec3::new(95, 6, 49);
    let source = ChunkCoord::of(from);
    let target = ChunkCoord::of(from + IVec3::X);
    let far = ChunkCoord(source.0 + IVec3::X * 3);
    let wall = Tile::new(noumena_world::MaterialIndex(1), Shape::Solid);
    let air = Tile::new(noumena_world::MaterialIndex(0), Shape::Open);
    store.insert_loaded(source, Chunk::Uniform(wall));
    store.insert_loaded(target, Chunk::Uniform(wall));
    store.set_tile(
        &generator,
        from,
        air.with_liquid(noumena_world::LiquidKind::Water, 7),
    );
    store.set_tile(&generator, from + IVec3::X, air);
    store.insert_loaded(far, Chunk::Compressed(vec![0xff]));
    for c in store.unsettled() {
        store.settle(c);
    }
    store.wake(&generator, source);
    assert_blocked(&mut app);
}

#[test]
fn validating_a_dry_awake_source_leaves_unvisited_wake_candidates_absent() {
    let mut app = garden();
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    let dry = Chunk::Uniform(Tile::default()).compressed().unwrap();
    store.insert_loaded(BAD, dry.clone());
    let unused = ChunkCoord(BAD.0 + 2 * IVec3::X);
    store.insert_loaded(unused, dry);
    store.settle(unused);
    let remote = ChunkCoord(IVec3::new(14, 0, 2));
    store.insert_loaded(remote, Chunk::Compressed(vec![0xff]));
    store.settle(remote);
    assert!(run_tick(app.world_mut()));
    let store = app.world().resource::<ChunkStore>();
    assert_eq!(
        store
            .unchecked_compressed()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        [remote]
    );
    assert!(
        store
            .modified()
            .any(|(c, chunk)| c == unused && matches!(chunk, Chunk::Compressed(_)))
    );
    assert!(!store.contains(ChunkCoord(BAD.0 + 3 * IVec3::X)));
}
