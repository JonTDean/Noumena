use noumena_save::{SaveData, SaveHeader, SaveReader, write_save, write_save_indexed};
use serde::Deserialize;

fn sample() -> SaveData {
    SaveData {
        header: SaveHeader {
            format_version: noumena_save::SAVE_FORMAT_VERSION,
            game_version: "0.1.0".into(),
            seed: 1,
            config: [256, 256, 32, 20, 20],
            materials: vec!["noumena.base:air".into()],
            continent: vec![],
            tick: 7,
            speed: 1,
            view: [128, 128, 20],
            awake: vec![],
        },
        chunks: vec![([1, 2, 0], vec![5, 6, 7]), ([3, 4, 0], vec![8, 9])],
    }
}

#[derive(Deserialize)]
struct LegacyEntry {
    coord: [i32; 3],
    offset: u64,
    len: u32,
    checksum: u64,
}

#[test]
fn indexed_hashes_are_optional_and_payload_reads_stay_lazy() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.nsave");
    let data = sample();
    write_save(&path, &data).unwrap();
    assert!(SaveReader::open(&path).unwrap().chunk_hashes().is_none());
    let hashes = vec![([1, 2, 0], 123), ([3, 4, 0], 456)];
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    let mut reader = SaveReader::open(&path).unwrap();
    assert_eq!(reader.chunk_hashes(), Some(hashes.as_slice()));
    assert_eq!(reader.payload_reads(), 0);
    assert_eq!(reader.chunk([1, 2, 0]).unwrap(), Some(vec![5, 6, 7]));
    assert_eq!(reader.payload_reads(), 1);
    assert_eq!(reader.chunk([9, 9, 9]).unwrap(), None);
    assert_eq!(reader.payload_reads(), 1);
}

#[test]
fn index_offsets_start_after_the_checked_ecology_block() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.nsave");
    let data = sample();
    write_save_indexed(
        &path,
        &data,
        &[([1, 2, 0], 3)],
        &[([1, 2, 0], 123), ([3, 4, 0], 456)],
    )
    .unwrap();
    let bytes = std::fs::read(path).unwrap();
    let header_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let index_at = 24 + header_len;
    let index_len = u32::from_le_bytes(bytes[index_at..index_at + 4].try_into().unwrap()) as usize;
    let index = &bytes[index_at + 12..index_at + 12 + index_len];
    let legacy: Vec<LegacyEntry> = postcard::from_bytes(index).unwrap();
    assert_eq!(legacy.len(), 2);
    for (entry, (coord, payload)) in legacy.iter().zip(&data.chunks) {
        assert_eq!(entry.coord, *coord);
        let ecology_at = index_at + 12 + index_len;
        let ecology_len = u32::from_le_bytes(bytes[ecology_at..ecology_at + 4].try_into().unwrap());
        let start = ecology_at + 12 + ecology_len as usize + entry.offset as usize;
        let actual = &bytes[start..start + entry.len as usize];
        assert_eq!(actual, payload);
        assert_eq!(entry.checksum, xxhash_rust::xxh3::xxh3_64(actual));
    }
}

#[test]
fn incomplete_or_duplicate_hash_tables_do_not_replace_a_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.nsave");
    let data = sample();
    write_save(&path, &data).unwrap();
    let before = std::fs::read(&path).unwrap();
    for hashes in [
        vec![],
        vec![([1, 2, 0], 1)],
        vec![([1, 2, 0], 1), ([1, 2, 0], 2)],
        vec![([1, 2, 0], 1), ([9, 9, 9], 2)],
    ] {
        assert!(write_save_indexed(&path, &data, &[], &hashes).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}
