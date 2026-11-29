use super::*;
use noumena_save::write_save_indexed;
use noumena_world::{LifecyclePolicy, from_save_indexed};

pub(super) type Fixture = (
    tempfile::TempDir,
    std::path::PathBuf,
    SaveData,
    Vec<([i32; 3], u64)>,
    u64,
);

pub(super) fn fixture() -> Fixture {
    let (generator, registry, mut store) = world();
    edit(&generator, &registry, &mut store);
    for coord in store.unsettled() {
        store.settle(coord);
    }
    let hashes = store.chunk_hashes();
    let expected = world_hash(&generator, &registry, &store);
    let data = to_save(
        &generator,
        &registry,
        &store,
        17,
        1,
        IVec3::new(1000, 1000, 30),
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.nsave");
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    (dir, path, data, hashes, expected)
}

#[test]
fn view_first_load_and_status_hash_leave_cold_payloads_unread() {
    let (_dir, path, _, _, expected) = fixture();
    let mut loaded =
        from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    assert_eq!(loaded.store.payload_reads(), 1);
    assert_eq!(loaded.store.pending_chunks(), 2);
    assert_eq!(
        world_hash(&loaded.world_gen, &loaded.registry, &loaded.store),
        expected
    );
    assert_eq!(
        loaded.store.payload_reads(),
        1,
        "hashing does not force cold IO"
    );
    let cold = IVec3::new(1400, 600, 44);
    let coord = ChunkCoord::of(cold);
    loaded.store.prepare_chunks([coord]).unwrap();
    assert_eq!(loaded.store.tile(&loaded.world_gen, cold).flags(), 2);
    assert_eq!(loaded.store.payload_reads(), 2);
    loaded.store.prepare_chunks([coord]).unwrap();
    assert_eq!(
        loaded.store.payload_reads(),
        2,
        "a resident chunk is read only once"
    );
    assert_eq!(
        world_hash(&loaded.world_gen, &loaded.registry, &loaded.store),
        expected
    );
}

#[test]
fn wake_and_lifecycle_touch_only_deferred_metadata() {
    let (_dir, path, _, _, _) = fixture();
    let mut loaded =
        from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    let coord = ChunkCoord::of(IVec3::new(1400, 600, 44));
    loaded.store.wake(&loaded.world_gen, coord);
    loaded.store.update_lifecycle(
        &loaded.world_gen,
        &[coord].into(),
        1000,
        &LifecyclePolicy::default(),
    );
    assert_eq!(loaded.store.payload_reads(), 1);
    assert_eq!(loaded.store.pending_chunks(), 2);
    assert!(loaded.store.unsettled().contains(&coord));
}

#[test]
fn initial_view_damage_rejects_but_cold_damage_is_a_fallible_demand() {
    let (_dir, path, mut data, hashes, _) = fixture();
    let view = ChunkCoord::of(IVec3::new(1000, 1000, 30));
    let cold = ChunkCoord::of(IVec3::new(1400, 600, 44));
    data.chunks
        .iter_mut()
        .find(|(c, _)| *c == cold.0.to_array())
        .unwrap()
        .1 = vec![0xde, 0xad];
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    let mut loaded =
        from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    assert!(loaded.store.prepare_chunks([cold]).is_err());
    assert!(loaded.store.prepare_chunks([cold]).is_err());
    assert_eq!(
        loaded.store.payload_reads(),
        2,
        "cache a failed read until reload"
    );
    data.chunks
        .iter_mut()
        .find(|(c, _)| *c == view.0.to_array())
        .unwrap()
        .1 = vec![0xde, 0xad];
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    assert!(from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).is_err());
}

#[test]
fn owned_reader_survives_path_replacement_and_same_path_resave() {
    let (_dir, path, _, _, expected) = fixture();
    let mut loaded =
        from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    std::fs::rename(&path, path.with_extension("old")).unwrap();
    std::fs::write(&path, b"replacement").unwrap();
    let data = to_save(
        &loaded.world_gen,
        &loaded.registry,
        &loaded.store,
        17,
        1,
        loaded.view,
    )
    .unwrap();
    write_save_indexed(&path, &data, &[], &loaded.store.chunk_hashes()).unwrap();
    loaded
        .store
        .prepare_chunks([ChunkCoord::of(IVec3::new(1400, 600, 44))])
        .unwrap();
    let mut reader = SaveReader::open(&path).unwrap();
    let second = from_save(&mut reader, &base_materials()).unwrap();
    assert_eq!(
        world_hash(&second.world_gen, &second.registry, &second.store),
        expected
    );
}
