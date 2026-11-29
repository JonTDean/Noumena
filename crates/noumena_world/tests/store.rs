use std::collections::BTreeSet;

use bevy_math::IVec3;
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, LifecyclePolicy, LiquidKind, MaterialRegistry, Shape, Tile,
    WorldConfig, WorldGen, generate_chunk, world_hash,
};

/// Underground in the middle of a quarter-size world: chunk (31, 31, 1), local (8, 8, 14).
const DEEP: IVec3 = IVec3::new(1000, 1000, 30);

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

/// A tile no generator produces: granite carrying flag bits.
fn marker(registry: &MaterialRegistry, flags: u16) -> Tile {
    Tile::new(
        registry.index_of("noumena.base:granite").unwrap(),
        Shape::Solid,
    )
    .with_flags(flags)
}

#[test]
fn pristine_chunks_are_not_modified() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let read = store.tile(&world_gen, DEEP);
    let coord = ChunkCoord::of(DEEP);
    assert!(store.contains(coord));
    assert_eq!(
        read,
        generate_chunk(&world_gen, coord).get(ChunkCoord::local_index(DEEP))
    );
    assert!(!store.entry(&world_gen, coord).modified);
    assert_eq!(store.modified().count(), 0);
    let empty = world_hash(&world_gen, &registry, &ChunkStore::default());
    assert_eq!(
        world_hash(&world_gen, &registry, &store),
        empty,
        "reads never change the hash"
    );
}

#[test]
fn set_tile_marks_modified_dirty_and_wakes_neighbours() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let pos = IVec3::new(1000, 1000, 24);
    let coord = ChunkCoord::of(pos);
    let steps = [
        IVec3::X,
        IVec3::NEG_X,
        IVec3::Y,
        IVec3::NEG_Y,
        IVec3::Z,
        IVec3::NEG_Z,
    ];
    let neighbours = steps.map(|step| ChunkCoord(coord.0 + step));
    for c in neighbours.iter().chain([&coord]) {
        assert!(
            store.entry(&world_gen, *c).settled,
            "generated chunks start settled"
        );
    }
    store.set_tile(&world_gen, pos, marker(&registry, 1));
    let entry = store.entry(&world_gen, coord);
    assert!(entry.modified && !entry.settled);
    assert_eq!(store.dirty_levels(coord), 1 << 8);
    for c in neighbours {
        let entry = store.entry(&world_gen, c);
        assert!(!entry.settled && !entry.modified, "{c:?}");
    }
    assert_eq!(store.tile(&world_gen, pos), marker(&registry, 1));
    assert_eq!(store.take_dirty(), vec![(coord, 1 << 8)]);
    assert!(store.take_dirty().is_empty());
}

#[test]
fn edge_write_dirties_neighbour_level() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let west_edge = IVec3::new(992, 1000, 20);
    let coord = ChunkCoord::of(west_edge);
    store.set_tile(&world_gen, west_edge, marker(&registry, 2));
    let west = ChunkCoord(coord.0 - IVec3::X);
    assert_eq!(store.take_dirty(), vec![(west, 1 << 4), (coord, 1 << 4)]);
    let corner = IVec3::new(1023, 1023, 20);
    let c = ChunkCoord::of(corner);
    store.set_tile(&world_gen, corner, marker(&registry, 3));
    let dirty: Vec<ChunkCoord> = store.take_dirty().into_iter().map(|(c, _)| c).collect();
    assert_eq!(
        dirty,
        vec![c, ChunkCoord(c.0 + IVec3::X), ChunkCoord(c.0 + IVec3::Y)]
    );
}

#[test]
fn out_of_world_reads_are_ocean_or_edge_not_panics() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let sea = world_gen.config.sea_level as i32;
    let ocean = store.tile(&world_gen, IVec3::new(-1, 50, sea - 1));
    assert_eq!(
        (ocean.shape(), ocean.liquid_kind()),
        (Shape::Open, LiquidKind::Water)
    );
    let sky = store.tile(&world_gen, IVec3::new(5000, 50, sea + 3));
    assert_eq!(
        (sky.shape(), sky.liquid_kind()),
        (Shape::Open, LiquidKind::None)
    );
    assert_eq!(
        store.tile(&world_gen, IVec3::new(10, 10, -1)).shape(),
        Shape::Solid
    );
    assert_eq!(
        store.tile(&world_gen, IVec3::new(10, 10, 64)).shape(),
        Shape::Open
    );
    store.set_tile(&world_gen, IVec3::new(-1, 50, 10), marker(&registry, 4));
    assert_eq!(
        store.modified().count(),
        0,
        "writes outside the world are ignored"
    );
    assert!(!store.contains(ChunkCoord(IVec3::new(-1, 1, 0))));
}

#[test]
fn world_hash_independent_of_form() {
    let (world_gen, registry) = world();
    let (mut dense, mut compressed) = (ChunkStore::default(), ChunkStore::default());
    for store in [&mut dense, &mut compressed] {
        store.set_tile(&world_gen, DEEP, marker(&registry, 5));
        store.set_tile(
            &world_gen,
            DEEP + IVec3::new(40, 0, 0),
            marker(&registry, 6),
        );
    }
    let policy = LifecyclePolicy::default();
    compressed.update_lifecycle(
        &world_gen,
        &BTreeSet::new(),
        policy.compress_after_ticks,
        &policy,
    );
    assert!(
        compressed
            .modified()
            .all(|(_, chunk)| matches!(chunk, Chunk::Compressed(_)))
    );
    assert!(
        dense
            .modified()
            .all(|(_, chunk)| matches!(chunk, Chunk::Dense(_)))
    );
    let hash = world_hash(&world_gen, &registry, &dense);
    assert_eq!(world_hash(&world_gen, &registry, &compressed), hash);
}

#[test]
fn world_hash_changes_on_edit() {
    let (world_gen, registry) = world();
    let mut store = ChunkStore::default();
    let pristine = world_hash(&world_gen, &registry, &store);
    store.set_tile(&world_gen, DEEP, marker(&registry, 7));
    let one = world_hash(&world_gen, &registry, &store);
    store.set_tile(&world_gen, DEEP, marker(&registry, 8));
    let two = world_hash(&world_gen, &registry, &store);
    assert!(pristine != one && one != two && pristine != two);
    let (other, other_registry) = {
        let config = world_gen.config.clone();
        let mut registry = MaterialRegistry::default();
        (WorldGen::new(8, config, &mut registry).unwrap(), registry)
    };
    let other_hash = world_hash(&other, &other_registry, &ChunkStore::default());
    assert_ne!(other_hash, pristine, "the seed is part of the hash");
}

#[test]
fn insert_loaded_round_trip() {
    let (world_gen, registry) = world();
    let mut original = ChunkStore::default();
    original.set_tile(&world_gen, DEEP, marker(&registry, 9));
    original.set_tile(&world_gen, IVec3::new(1500, 700, 45), marker(&registry, 10));
    let saved: Vec<(ChunkCoord, Chunk)> = original
        .modified()
        .map(|(c, chunk)| (c, chunk.compressed().unwrap()))
        .collect();
    let mut loaded = ChunkStore::default();
    for (coord, chunk) in saved {
        loaded.insert_loaded(coord, chunk);
    }
    let hash = world_hash(&world_gen, &registry, &original);
    assert_eq!(world_hash(&world_gen, &registry, &loaded), hash);
    assert_eq!(loaded.tile(&world_gen, DEEP), marker(&registry, 9));
    let entry = loaded.entry(&world_gen, ChunkCoord::of(DEEP));
    assert!(
        entry.modified && !entry.settled,
        "loaded chunks re-check their liquids"
    );
}
