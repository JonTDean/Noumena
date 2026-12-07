use std::collections::BTreeSet;

use bevy_math::IVec3;
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, LifecyclePolicy, MaterialRegistry, Shape, Tile, WorldConfig,
    WorldGen, active_set,
};

fn world() -> (WorldGen, MaterialRegistry) {
    let config = WorldConfig {
        width: 2048,
        depth: 2048,
        ..WorldConfig::default()
    };
    let mut registry = MaterialRegistry::default();
    let world_gen = WorldGen::new(7, config, &mut registry).unwrap();
    (world_gen, registry)
}

fn marker(registry: &MaterialRegistry) -> Tile {
    Tile::new(
        registry.index_of("noumena.base:granite").unwrap(),
        Shape::Solid,
    )
    .with_flags(99)
}

fn chunk(x: i32, y: i32, z: i32) -> ChunkCoord {
    ChunkCoord(IVec3::new(x, y, z))
}

/// The storage form of one modified chunk.
fn form(store: &ChunkStore, coord: ChunkCoord) -> &'static str {
    store
        .modified()
        .find(|(c, _)| *c == coord)
        .map_or("absent", |(_, chunk)| match chunk {
            Chunk::Uniform(_) => "uniform",
            Chunk::Dense(_) => "dense",
            Chunk::Compressed(_) => "compressed",
            Chunk::Deferred(_) => "deferred",
        })
}

#[test]
fn active_set_includes_margin_and_unsettled() {
    let (world_gen, _) = world();
    let view = BTreeSet::from([chunk(30, 30, 2)]);
    let unsettled = BTreeSet::from([chunk(10, 40, 1)]);
    let set = active_set(&view, &unsettled, &LifecyclePolicy::default(), &world_gen);
    for dx in -1..=1 {
        for dy in -1..=1 {
            assert!(set.contains(&chunk(30 + dx, 30 + dy, 2)));
        }
    }
    assert!(!set.contains(&chunk(32, 30, 2)) && !set.contains(&chunk(30, 30, 1)));
    let steps = [
        IVec3::ZERO,
        IVec3::X,
        IVec3::NEG_X,
        IVec3::Y,
        IVec3::NEG_Y,
        IVec3::Z,
        IVec3::NEG_Z,
    ];
    for step in steps {
        assert!(
            set.contains(&ChunkCoord(IVec3::new(10, 40, 1) + step)),
            "{step}"
        );
    }
    assert!(
        !set.contains(&chunk(11, 41, 1)),
        "diagonals are not neighbours"
    );
    assert_eq!(set.len(), 9 + 7);
}

#[test]
fn active_set_clips_to_world() {
    let (world_gen, _) = world();
    let extent = world_gen.config.chunk_extent();
    let view = BTreeSet::from([chunk(0, 0, 0)]);
    let corner = chunk(extent.x - 1, extent.y - 1, extent.z - 1);
    let set = active_set(
        &view,
        &BTreeSet::from([corner]),
        &LifecyclePolicy::default(),
        &world_gen,
    );
    assert_eq!(set.len(), 4 + 4);
    assert!(
        set.iter()
            .all(|c| c.0.cmpge(IVec3::ZERO).all() && c.0.cmplt(extent).all())
    );
}

#[test]
fn compress_only_after_delay() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let pos = IVec3::new(1000, 1000, 30);
    let coord = ChunkCoord::of(pos);
    store.set_tile(&world_gen, pos, marker(&registry));
    let policy = LifecyclePolicy::default();
    assert_eq!((policy.margin, policy.compress_after_ticks), (1, 600));
    let none = BTreeSet::new();
    store.update_lifecycle(&world_gen, &BTreeSet::from([coord]), 100, &policy);
    store.update_lifecycle(&world_gen, &none, 699, &policy);
    assert_eq!(form(&store, coord), "dense");
    store.update_lifecycle(&world_gen, &none, 700, &policy);
    assert_eq!(form(&store, coord), "compressed");
    assert_eq!(
        store.tile(&world_gen, pos),
        marker(&registry),
        "reading decompresses"
    );
    assert_eq!(form(&store, coord), "dense");
}

#[test]
fn no_flip_flop_at_boundary() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let (a, b) = (chunk(31, 31, 1), chunk(32, 31, 1));
    store.set_tile(&world_gen, a.origin() + IVec3::splat(3), marker(&registry));
    store.set_tile(&world_gen, b.origin() + IVec3::splat(3), marker(&registry));
    let policy = LifecyclePolicy {
        margin: 0,
        compress_after_ticks: 600,
    };
    for tick in 0..2000u64 {
        let view = BTreeSet::from([if tick % 2 == 0 { a } else { b }]);
        let active = active_set(&view, &BTreeSet::new(), &policy, &world_gen);
        store.update_lifecycle(&world_gen, &active, tick, &policy);
        assert_eq!(
            (form(&store, a), form(&store, b)),
            ("dense", "dense"),
            "tick {tick}"
        );
    }
}

#[test]
fn pristine_inactive_chunks_are_evicted() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let read = chunk(20, 20, 1);
    let _ = store.tile(&world_gen, read.origin());
    let written = chunk(40, 20, 1);
    store.set_tile(&world_gen, written.origin(), marker(&registry));
    let policy = LifecyclePolicy::default();
    let none = BTreeSet::new();
    store.update_lifecycle(&world_gen, &none, 599, &policy);
    assert!(store.contains(read) && store.contains(written));
    store.update_lifecycle(&world_gen, &none, 600, &policy);
    assert!(
        !store.contains(read),
        "pristine chunks are regenerated, not kept"
    );
    assert!(store.contains(written), "modified chunks are never evicted");
}

#[test]
fn memory_counts_dense_chunks() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    assert_eq!(store.memory_bytes(), 0);
    store.set_tile(&world_gen, IVec3::new(1000, 1000, 30), marker(&registry));
    let dense = store.memory_bytes();
    assert!(dense >= 16_384 * 4, "a dense chunk is 64 KiB, got {dense}");
    let policy = LifecyclePolicy::default();
    store.update_lifecycle(&world_gen, &BTreeSet::new(), 600, &policy);
    assert!(
        store.memory_bytes() < dense / 4,
        "compressed: {}",
        store.memory_bytes()
    );
}

#[test]
fn unsettled_lists_written_chunks_and_loaded_ones() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let _ = store.tile(&world_gen, IVec3::new(100, 900, 30));
    assert!(
        store.unsettled().is_empty(),
        "generated chunks start settled"
    );
    let pos = IVec3::new(1000, 1000, 30);
    store.set_tile(&world_gen, pos, marker(&registry));
    let written = ChunkCoord::of(pos);
    let mut awake = BTreeSet::from([written]);
    for step in [
        IVec3::X,
        IVec3::NEG_X,
        IVec3::Y,
        IVec3::NEG_Y,
        IVec3::Z,
        IVec3::NEG_Z,
    ] {
        awake.insert(ChunkCoord(written.0 + step));
    }
    assert_eq!(store.unsettled(), awake);
    let loaded = chunk(50, 50, 2);
    store.insert_loaded(loaded, Chunk::Uniform(marker(&registry)));
    assert!(store.unsettled().contains(&loaded));
    store.settle(written);
    awake.remove(&written);
    awake.insert(loaded);
    assert_eq!(store.unsettled(), awake);
}
