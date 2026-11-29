use noumena_world::{CHUNK_TILES, CodecError, MaterialIndex, Shape, Tile, codec};
use proptest::prelude::*;

fn tile(material: u16) -> Tile {
    Tile::new(MaterialIndex(material), Shape::Solid)
}

#[test]
fn encode_is_deterministic() {
    let mut tiles = [tile(7); CHUNK_TILES];
    for (i, slot) in tiles.iter_mut().enumerate().step_by(3) {
        *slot = tile((i % 50) as u16);
    }
    assert_eq!(codec::encode(&tiles), codec::encode(&tiles));
}

#[test]
fn decode_rejects_truncated_and_reordered_input() {
    let mut tiles = [tile(1); CHUNK_TILES];
    tiles[0] = tile(2);
    let bytes = codec::encode(&tiles);
    assert!(codec::decode(&bytes[..bytes.len() / 2]).is_err());
    assert!(codec::decode(&[]).is_err());
    let plain = zstd::bulk::decompress(&bytes, 1 << 20).unwrap();
    let mut swapped = plain.clone();
    // The palette starts after the 2-byte length and 1-byte width; swap its two entries.
    swapped.copy_within(3..7, 7);
    swapped[3..7].copy_from_slice(&plain[7..11]);
    let reencoded = zstd::bulk::compress(&swapped, 3).unwrap();
    assert_eq!(
        codec::decode(&reencoded).err(),
        Some(CodecError::PaletteOrder)
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn decode_rejects_garbage(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        prop_assert!(codec::decode(&bytes).is_err());
        let framed = zstd::bulk::compress(&bytes, 3).unwrap();
        prop_assert!(codec::decode(&framed).is_err());
    }

}
