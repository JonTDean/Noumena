mod commitments;
mod deferred;

// Saving and loading a world through save_glue and the save format.

use bevy_math::IVec3;
use noumena_save::{SaveData, SaveReader, write_save};
use noumena_world::{
    ChunkCoord, ChunkStore, LoadError, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
    base_materials, from_save, save_order, to_save, world_hash,
};

fn world() -> (WorldGen, MaterialRegistry, ChunkStore) {
    let config = WorldConfig {
        width: 2048,
        depth: 2048,
        ..WorldConfig::default()
    };
    let mut registry = MaterialRegistry::default();
    let world_gen = WorldGen::new(7, config, &mut registry).unwrap();
    (world_gen, registry, ChunkStore::default())
}

fn edit(world_gen: &WorldGen, registry: &MaterialRegistry, store: &mut ChunkStore) {
    let granite = registry.index_of("noumena.base:granite").unwrap();
    for (n, pos) in [
        IVec3::new(1000, 1000, 30),
        IVec3::new(1400, 600, 44),
        IVec3::new(40, 2000, 10),
    ]
    .into_iter()
    .enumerate()
    {
        store.set_tile(
            world_gen,
            pos,
            Tile::new(granite, Shape::Solid).with_flags(n as u16 + 1),
        );
    }
}

fn save_and_open(data: &SaveData) -> (tempfile::TempDir, SaveReader) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    write_save(&path, data).unwrap();
    let reader = SaveReader::open(&path).unwrap();
    (dir, reader)
}

#[test]
fn world_round_trip_same_hash() {
    let (world_gen, registry, mut store) = world();
    edit(&world_gen, &registry, &mut store);
    let view = IVec3::new(1400, 600, 44);
    let data = to_save(&world_gen, &registry, &store, 600, 2, view).unwrap();
    let (_dir, mut reader) = save_and_open(&data);
    let loaded = from_save(&mut reader, &base_materials()).unwrap();
    assert_eq!((loaded.tick, loaded.speed, loaded.view), (600, 2, view));
    let hash = world_hash(&world_gen, &registry, &store);
    assert_eq!(
        world_hash(&loaded.world_gen, &loaded.registry, &loaded.store),
        hash
    );
    let mut store = loaded.store;
    let tile = store.tile(&loaded.world_gen, IVec3::new(1000, 1000, 30));
    assert_eq!(tile.flags(), 1, "the edited tile came back");
}

#[test]
fn pristine_chunks_not_written() {
    let (world_gen, registry, mut store) = world();
    for x in 0..10 {
        let _ = store.tile(&world_gen, IVec3::new(x * 32, 500, 30));
    }
    edit(&world_gen, &registry, &mut store);
    let data = to_save(&world_gen, &registry, &store, 0, 1, IVec3::ZERO).unwrap();
    assert_eq!(data.chunks.len(), store.modified().count());
    assert_eq!(
        data.chunks.len(),
        3,
        "only the three edited chunks are saved"
    );
}

#[test]
fn registry_order_survives_save() {
    let (world_gen, registry, mut store) = world();
    edit(&world_gen, &registry, &mut store);
    let data = to_save(&world_gen, &registry, &store, 0, 1, IVec3::ZERO).unwrap();
    let (_dir, mut reader) = save_and_open(&data);
    let mut defs = base_materials();
    defs.reverse();
    let loaded = from_save(&mut reader, &defs).unwrap();
    assert_eq!(
        loaded.registry.ids(),
        registry.ids(),
        "a save keeps its own material order"
    );
    let hash = world_hash(&world_gen, &registry, &store);
    assert_eq!(
        world_hash(&loaded.world_gen, &loaded.registry, &loaded.store),
        hash
    );
}

#[test]
fn corrupt_chunk_payload_is_an_error() {
    let (world_gen, registry, mut store) = world();
    edit(&world_gen, &registry, &mut store);
    let mut data = to_save(&world_gen, &registry, &store, 0, 1, IVec3::ZERO).unwrap();
    data.chunks[1].1 = vec![0xde, 0xad, 0xbe, 0xef];
    let (_dir, mut reader) = save_and_open(&data);
    let error = from_save(&mut reader, &base_materials())
        .err()
        .expect("a bad chunk is refused");
    assert!(matches!(error, LoadError::Chunk { .. }), "{error:?}");
}

#[test]
fn missing_material_is_an_error() {
    let (world_gen, registry, store) = world();
    let data = to_save(&world_gen, &registry, &store, 0, 1, IVec3::ZERO).unwrap();
    let (_dir, mut reader) = save_and_open(&data);
    let defs: Vec<_> = base_materials()
        .into_iter()
        .filter(|d| d.id != "noumena.base:clay")
        .collect();
    assert!(matches!(
        from_save(&mut reader, &defs),
        Err(LoadError::World(_))
    ));
}

#[test]
fn chunks_load_nearest_the_view_first() {
    let coords = [[5, 5, 1], [0, 0, 0], [2, 1, 1], [9, 0, 3]];
    let order = save_order(&coords, IVec3::new(2 * 32 + 5, 32 + 5, 16 + 5));
    assert_eq!(order, vec![[2, 1, 1], [0, 0, 0], [5, 5, 1], [9, 0, 3]]);
}

#[test]
fn awake_chunks_stay_awake() {
    let (world_gen, registry, mut store) = world();
    edit(&world_gen, &registry, &mut store);
    let pristine_awake = ChunkCoord(IVec3::new(20, 20, 1));
    store.wake(&world_gen, pristine_awake);
    let data = to_save(&world_gen, &registry, &store, 0, 1, IVec3::ZERO).unwrap();
    let (_dir, mut reader) = save_and_open(&data);
    let loaded = from_save(&mut reader, &base_materials()).unwrap();
    let unsettled = loaded.store.unsettled();
    assert!(
        store.unsettled().is_subset(&unsettled),
        "every awake chunk is awake after loading"
    );
    assert!(
        unsettled.contains(&pristine_awake),
        "even pristine ones, which aren't saved"
    );
}

#[test]
fn settled_modified_chunks_stay_settled() {
    let (world_gen, registry, mut store) = world();
    edit(&world_gen, &registry, &mut store);
    let settled = ChunkCoord::of(IVec3::new(1000, 1000, 30));
    store.settle(settled);
    let data = to_save(&world_gen, &registry, &store, 17, 1, IVec3::ZERO).unwrap();
    let (_dir, mut reader) = save_and_open(&data);
    let loaded = from_save(&mut reader, &base_materials()).unwrap();
    assert_eq!(loaded.store.unsettled(), store.unsettled());
}

#[test]
fn out_of_world_chunk_coordinate_is_rejected_without_overflow() {
    let (world_gen, registry, mut store) = world();
    edit(&world_gen, &registry, &mut store);
    let mut data = to_save(&world_gen, &registry, &store, 17, 1, IVec3::splat(i32::MIN)).unwrap();
    data.chunks[0].0 = [i32::MAX; 3];
    let (_dir, mut reader) = save_and_open(&data);
    assert!(matches!(
        from_save(&mut reader, &base_materials()),
        Err(LoadError::Save(_))
    ));
}
