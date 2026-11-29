use bevy_math::IVec3;
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, LifecyclePolicy, LiquidKind, MaterialIndex, MaterialRegistry,
    Shape, Tile, WorldConfig, WorldGen,
};

#[test]
fn topology_revisions_track_slices_independently_of_streaming_and_storage() {
    let config = WorldConfig {
        width: 64,
        depth: 64,
        ..WorldConfig::default()
    };
    let generator = WorldGen::new(1, config, &mut MaterialRegistry::default()).unwrap();
    let mut store = ChunkStore::default();
    let pos = IVec3::new(1, 1, 2);
    let upper = pos + IVec3::Z;
    let coord = ChunkCoord::of(pos);
    let untouched = store.walkability_revision(upper);
    assert_ne!(untouched, ChunkStore::default().walkability_revision(upper));
    let ramp = Tile::new(MaterialIndex(0), Shape::RampN);
    store.set_tile(&generator, pos, ramp);
    let first = store.walkability_revision(pos);
    assert_ne!(untouched, first);
    let shallow = ramp.with_liquid(LiquidKind::Water, 2);
    store.set_tile(&generator, pos, shallow.with_flags(7));
    store.take_dirty();
    let hash = store.content_hash();
    store.update_lifecycle(
        &generator,
        &Default::default(),
        1000,
        &LifecyclePolicy::default(),
    );
    store.try_chunk(&generator, coord).unwrap();
    assert_eq!(first, store.walkability_revision(pos));
    assert_eq!(hash, store.content_hash());
    store.set_tile(&generator, pos, shallow.with_liquid(LiquidKind::Water, 3));
    let flooded = store.walkability_revision(pos);
    assert_ne!(first, flooded);
    store.set_tile(&generator, pos, ramp.with_liquid(LiquidKind::Magma, 1));
    assert_eq!(flooded, store.walkability_revision(pos));
    store.set_tile(&generator, pos, ramp);
    let drained = store.walkability_revision(pos);
    store.set_tile(&generator, pos, Tile::new(MaterialIndex(0), Shape::RampE));
    assert_ne!(drained, store.walkability_revision(pos));
    assert_eq!(untouched, store.walkability_revision(upper));
    let before_raw = store.content_hash();
    store
        .entry(&generator, coord)
        .chunk
        .set(ChunkCoord::local_index(pos), ramp);
    assert_ne!(before_raw, store.content_hash());
    let raw = store.walkability_revision(upper);
    assert_ne!(untouched, raw);
    store.insert_loaded(coord, Chunk::Uniform(ramp));
    assert_ne!(raw, store.walkability_revision(upper));
}

#[test]
fn walkability_distinguishes_open_shaft_from_blocking_terrain() {
    let tile = |shape| Tile::new(MaterialIndex(0), shape);
    for shape in [
        Shape::Floor,
        Shape::StairsUp,
        Shape::StairsDown,
        Shape::StairsBoth,
        Shape::RampN,
        Shape::RampE,
        Shape::RampS,
        Shape::RampW,
    ] {
        assert!(tile(shape).is_walkable());
        assert!(!tile(shape).with_liquid(LiquidKind::Magma, 1).is_walkable());
    }
    assert!(!tile(Shape::Open).is_walkable());
    assert_eq!(tile(Shape::Open).traversal_shape(), Shape::Open);
    assert_eq!(
        tile(Shape::Open)
            .with_liquid(LiquidKind::Water, 3)
            .traversal_shape(),
        Shape::Solid
    );
}

#[test]
fn fallible_chunk_read_reports_invalid_compressed_input() {
    let config = WorldConfig {
        width: 64,
        depth: 64,
        ..WorldConfig::default()
    };
    let generator = WorldGen::new(1, config, &mut MaterialRegistry::default()).unwrap();
    let mut store = ChunkStore::default();
    let coord = ChunkCoord(IVec3::ZERO);
    store.insert_loaded(coord, Chunk::Compressed(vec![0xff]));
    assert!(store.try_chunk(&generator, coord).is_err());
}
