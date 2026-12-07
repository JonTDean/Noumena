pub fn legacy_cases() -> impl Iterator<Item = (Vec<u8>, bool, bool)> {
    [
        (include_str!("fixtures/plain.hex"), false, false),
        (include_str!("fixtures/sleep.hex"), true, false),
        (include_str!("fixtures/indexed.hex"), true, true),
    ]
    .into_iter()
    .map(|(hex, quiet, indexed)| {
        let digits: String = hex.split_whitespace().collect();
        let (pairs, remainder) = digits.as_bytes().as_chunks::<2>();
        assert!(remainder.is_empty(), "fixture must contain complete bytes");
        let bytes = pairs
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        (bytes, quiet, indexed)
    })
}
