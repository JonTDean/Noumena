use bevy_math::IVec3;
use noumena_navigation::{MapError, NavigationBounds, NavigationMap};
use noumena_save::{SaveReader, write_save_indexed};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, CodecError, LoadedWorld, MaterialIndex, MaterialRegistry, Shape,
    Tile, WorldConfig, WorldGen, base_materials, from_save_indexed, to_save,
};

const POSITIONS: [IVec3; 3] = [
    IVec3::new(200, 0, 16),
    IVec3::new(300, 0, 16),
    IVec3::new(400, 0, 16),
];

fn indexed_donor() -> (tempfile::TempDir, LoadedWorld) {
    let mut registry = MaterialRegistry::default();
    let mut store = ChunkStore::default();
    let config = WorldConfig {
        width: 512,
        depth: 512,
        ..WorldConfig::default()
    };
    let generator = WorldGen::new(7, config, &mut registry).unwrap();
    for p in POSITIONS {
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
    let loaded = from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    (dir, loaded)
}

#[test]
fn bounded_snapshots_read_only_required_cold_inputs_even_when_all_liquids_sleep() {
    let (_dir, mut loaded) = indexed_donor();
    let positions = POSITIONS;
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

fn donor_chunk(donor: &LoadedWorld, p: IVec3) -> Chunk {
    donor
        .store
        .modified()
        .find(|(c, _)| *c == ChunkCoord::of(p))
        .unwrap()
        .1
        .clone()
}

fn transfer_and_demand(already_pending: bool, corrupt: bool) {
    let (_dir, donor) = indexed_donor();
    let mut dest = ChunkStore::default();
    let p = POSITIONS[usize::from(corrupt)];
    let coord = ChunkCoord::of(p);
    let sentinel = ChunkCoord::of(POSITIONS[2]);
    if already_pending {
        dest.insert_loaded(sentinel, donor_chunk(&donor, POSITIONS[2]));
    }
    // Cache the old terrain and hash, then replace it with an unverified saved representation.
    dest.insert_loaded(coord, Chunk::Uniform(Tile::default()));
    let bounds = NavigationBounds::clipped(&donor.world_gen, p, p).unwrap();
    let mut map = NavigationMap::build(&donor.world_gen, &mut dest, bounds).unwrap();
    assert!(!map.is_walkable(p));
    let before = dest.content_hash();
    assert_eq!(dest.pending_chunks(), usize::from(already_pending));
    dest.insert_loaded(coord, donor_chunk(&donor, p));
    assert_eq!(dest.pending_chunks(), 1 + usize::from(already_pending));
    assert_ne!(dest.content_hash(), before);
    let commitment = dest
        .chunk_hashes()
        .into_iter()
        .find(|(c, _)| *c == coord.0.to_array());
    assert_eq!(
        commitment,
        donor
            .store
            .chunk_hashes()
            .into_iter()
            .find(|(c, _)| *c == coord.0.to_array())
    );
    assert!(!map.is_current(&dest));
    assert_eq!(bounds.required_chunks().collect::<Vec<_>>(), [coord]);
    assert_eq!(donor.store.payload_reads(), 0);
    let outcome = map.refresh(&donor.world_gen, &mut dest);
    if corrupt {
        assert!(
            matches!(outcome, Err(MapError::Terrain(CodecError::Saved(ref e))) if e.contains("logical hash"))
        );
        assert!(!map.is_current(&dest));
        // Replacing a rejected pending payload must also release its pending count without IO.
        assert_eq!(dest.pending_chunks(), 1 + usize::from(already_pending));
        dest.insert_loaded(coord, Chunk::Uniform(Tile::default()));
    } else {
        assert_eq!(outcome, Ok(true));
        assert!(map.is_walkable(p));
    }
    assert_eq!(dest.pending_chunks(), usize::from(already_pending));
    assert_eq!(donor.store.payload_reads(), 1);
    if already_pending {
        dest.prepare_chunks([coord, sentinel]).unwrap();
        assert_eq!(dest.pending_chunks(), 0);
        assert_eq!(donor.store.payload_reads(), 2);
    }
}

#[test]
fn cold_replacements_in_an_initially_ready_store() {
    for corrupt in [false, true] {
        transfer_and_demand(false, corrupt);
    }
}

#[test]
fn cold_replacements_preserve_other_pending_inputs() {
    for corrupt in [false, true] {
        transfer_and_demand(true, corrupt);
    }
}

#[test]
fn preparing_two_transferred_donors_together_consumes_both_counts_once() {
    let (_dir, donor) = indexed_donor();
    let mut dest = ChunkStore::default();
    let coords = [POSITIONS[0], POSITIONS[2]].map(|p| {
        let coord = ChunkCoord::of(p);
        dest.insert_loaded(coord, donor_chunk(&donor, p));
        coord
    });
    assert_eq!(dest.pending_chunks(), 2);
    assert_eq!(donor.store.payload_reads(), 0);
    dest.prepare_chunks(coords).unwrap();
    dest.prepare_chunks(coords).unwrap();
    assert_eq!(dest.pending_chunks(), 0);
    assert_eq!(donor.store.payload_reads(), 2);
}
