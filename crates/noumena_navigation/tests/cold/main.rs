use bevy_math::IVec3;
use noumena_navigation::{MapError, NavigationBounds, NavigationMap};
use noumena_save::{SaveReader, write_save_indexed};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, MaterialIndex, MaterialRegistry, Shape, Tile, WorldConfig,
    WorldGen, base_materials, from_save_indexed, to_save,
};

#[test]
fn bounded_snapshots_read_only_required_cold_inputs_even_when_all_liquids_sleep() {
    let mut registry = MaterialRegistry::default();
    let mut store = ChunkStore::default();
    let config = WorldConfig {
        width: 512,
        depth: 512,
        ..WorldConfig::default()
    };
    let generator = WorldGen::new(7, config, &mut registry).unwrap();
    let positions = [
        IVec3::new(200, 0, 16),
        IVec3::new(300, 0, 16),
        IVec3::new(400, 0, 16),
    ];
    for p in positions {
        let coord = ChunkCoord::of(p);
        store.insert_loaded(
            coord,
            Chunk::Uniform(Tile::new(MaterialIndex(0), Shape::Floor)),
        );
        store.settle(coord);
    }

    let data = to_save(&generator, &registry, &store, 0, 1, IVec3::ZERO).unwrap();
    let mut hashes = store.chunk_hashes();
    hashes[1].1 ^= 1;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cold.nsave");
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    let mut loaded =
        from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    assert!(loaded.store.unsettled().is_empty());
    assert_eq!(loaded.store.payload_reads(), 0);
    let bounds = |p| NavigationBounds::clipped(&loaded.world_gen, p, p + IVec3::X).unwrap();
    let revision = loaded.store.walkability_revision(positions[0]);
    let map =
        NavigationMap::build(&loaded.world_gen, &mut loaded.store, bounds(positions[0])).unwrap();
    assert!(map.is_walkable(positions[0]));
    assert_eq!(revision, loaded.store.walkability_revision(positions[0]));
    assert_eq!(loaded.store.payload_reads(), 1);
    let invalid = NavigationMap::build(&loaded.world_gen, &mut loaded.store, bounds(positions[1]));
    assert!(matches!(invalid, Err(MapError::Terrain(_))));
    assert_eq!(loaded.store.payload_reads(), 2);
    assert_eq!(loaded.store.pending_chunks(), 2);
    assert!(map.is_current(&loaded.store));
}
