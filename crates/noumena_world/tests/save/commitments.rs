use super::deferred::fixture;
use super::*;
use noumena_save::write_save_indexed;
use noumena_world::from_save_indexed;

#[test]
fn logical_commitment_is_verified_independently_when_resolving() {
    let (_dir, path, data, mut hashes, _) = fixture();
    let cold = ChunkCoord::of(IVec3::new(1400, 600, 44));
    hashes
        .iter_mut()
        .find(|(c, _)| *c == cold.0.to_array())
        .unwrap()
        .1 ^= 1;
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    let mut eager = SaveReader::open(&path).unwrap();
    assert!(from_save(&mut eager, &base_materials()).is_err());
    let mut loaded =
        from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    assert!(
        loaded
            .store
            .prepare_chunks([cold])
            .unwrap_err()
            .to_string()
            .contains("logical hash")
    );
}

#[test]
fn transferring_a_cold_chunk_preserves_commitment_and_pending_state() {
    let (_dir, path, _, _, _) = fixture();
    let loaded = from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    let pos = IVec3::new(1400, 600, 44);
    let coord = ChunkCoord::of(pos);
    let chunk = loaded
        .store
        .modified()
        .find(|(c, _)| *c == coord)
        .unwrap()
        .1
        .clone();
    let hash = loaded
        .store
        .chunk_hashes()
        .into_iter()
        .find(|(c, _)| *c == coord.0.to_array())
        .unwrap();
    let mut destination = ChunkStore::default();
    for _ in 0..2 {
        destination.insert_loaded(coord, chunk.clone());
        assert_eq!(destination.pending_chunks(), 1);
        assert_eq!(destination.chunk_hashes(), vec![hash]);
        assert_eq!(
            loaded.store.payload_reads(),
            1,
            "transferring and hashing do no IO"
        );
    }
    assert_eq!(
        destination
            .try_chunk(&loaded.world_gen, coord)
            .unwrap()
            .get(ChunkCoord::local_index(pos))
            .flags(),
        2
    );
    assert_eq!(destination.pending_chunks(), 0);
    assert_eq!(loaded.store.payload_reads(), 2);
}
