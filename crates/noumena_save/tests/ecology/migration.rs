#[path = "fixtures.rs"]
mod fixtures;
use noumena_save::SaveReader;

#[test]
fn actual_v1_headers_preserve_extensions() {
    for (bytes, sleep, indexed) in fixtures::legacy_cases() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy.nsave");
        std::fs::write(&path, bytes).unwrap();
        let mut reader = SaveReader::open(&path).unwrap();
        assert_eq!(reader.header().format_version, 3);
        assert_eq!(reader.take_ecology(), Some(Default::default()));
        assert_eq!(reader.header().tick, 42);
        assert_eq!(reader.header().awake, [[0, 0, 1]]);
        assert_eq!(
            reader.liquid_sleep(),
            if sleep { &[([0, 0, 1], 3)][..] } else { &[] }
        );
        assert_eq!(reader.chunk_hashes().is_some(), indexed);
        assert_eq!(reader.payload_reads(), 0);
        for coord in [[0, 0, 1], [7, 7, 1]] {
            assert!(!reader.chunk(coord).unwrap().unwrap().is_empty());
        }
    }
}
