use bevy_math::IVec3;
use noumena_world::{
    ChunkCoord, ChunkStore, LiquidKind, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
    generate_chunk,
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
    let (world_gen, _) = world();
    let mut store = ChunkStore::default();
    let read = store.tile(&world_gen, DEEP);
    let coord = ChunkCoord::of(DEEP);
    assert!(store.contains(coord));
    assert_eq!(
        read,
        generate_chunk(&world_gen, coord).get(ChunkCoord::local_index(DEEP))
    );
    assert!(!store.entry(&world_gen, coord).modified);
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
    assert_eq!(entry.dirty_levels, 1 << 8);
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
    assert!(!store.contains(ChunkCoord(IVec3::new(-1, 1, 0))));
}
