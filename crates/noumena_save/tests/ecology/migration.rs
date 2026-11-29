use noumena_save::SaveReader;

#[test]
fn actual_v1_headers_preserve_extensions() {
    for (hex, sleep, indexed) in [
        (include_str!("fixtures/plain.hex"), false, false),
        (include_str!("fixtures/sleep.hex"), true, false),
        (include_str!("fixtures/indexed.hex"), true, true),
    ] {
        let bytes = decode(hex);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy.nsave");
        std::fs::write(&path, bytes).unwrap();
        let mut reader = SaveReader::open(&path).unwrap();
        assert_eq!(reader.header().format_version, 2);
        assert_eq!(reader.take_ecology(), Default::default());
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

fn decode(hex: &str) -> Vec<u8> {
    let digits: String = hex.split_whitespace().collect();
    digits
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
