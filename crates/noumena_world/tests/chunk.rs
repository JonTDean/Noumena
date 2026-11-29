use noumena_world::{
    CHUNK_TILES, Chunk, CodecError, LiquidKind, MaterialIndex, Shape, Tile, codec,
};
use proptest::prelude::*;

fn tile(material: u16) -> Tile {
    Tile::new(MaterialIndex(material), Shape::Solid)
}

fn dense(tiles: &[Tile; CHUNK_TILES]) -> Chunk {
    Chunk::Dense(Box::new(*tiles))
}

/// Any valid tile, built from raw fields so every shape, kind, depth and flag appears.
fn any_tile() -> impl Strategy<Value = Tile> {
    (0u32..4096, 0u32..10, 0u32..3, 0u32..8, 0u32..2048).prop_map(|(m, s, k, d, f)| {
        Tile::from_bits(m | s << 12 | k << 16 | d << 18 | f << 21).unwrap()
    })
}

/// A chunk drawn from a palette of 1–40 tiles; a seeded xorshift picks each tile's entry.
fn any_chunk() -> impl Strategy<Value = Box<[Tile; CHUNK_TILES]>> {
    (prop::collection::vec(any_tile(), 1..=40), any::<u64>()).prop_map(|(palette, seed)| {
        let mut state = seed | 1;
        let mut tiles = Box::new([Tile::default(); CHUNK_TILES]);
        for slot in tiles.iter_mut() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *slot = palette[(state % palette.len() as u64) as usize];
        }
        tiles
    })
}

#[test]
fn uniform_set_expands_to_dense() {
    let mut chunk = Chunk::Uniform(tile(1));
    chunk.set(5, tile(1));
    assert!(
        matches!(chunk, Chunk::Uniform(_)),
        "an equal write keeps it uniform"
    );
    chunk.set(5, tile(2));
    assert!(matches!(chunk, Chunk::Dense(_)));
    assert_eq!((chunk.get(5), chunk.get(4)), (tile(2), tile(1)));
}

#[test]
fn normalized_collapses_identical_dense() {
    let water = tile(3).with_liquid(LiquidKind::Water, 2);
    let chunk = dense(&[water; CHUNK_TILES]).normalized();
    assert!(matches!(chunk, Chunk::Uniform(t) if t == water));
    let mut mixed = [water; CHUNK_TILES];
    mixed[CHUNK_TILES - 1] = tile(4);
    assert!(matches!(dense(&mixed).normalized(), Chunk::Dense(_)));
}

#[test]
#[should_panic(expected = "decompress before reading")]
fn get_on_compressed_panics() {
    let chunk = Chunk::Uniform(tile(1)).compressed().unwrap();
    let _ = chunk.get(0);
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

    #[test]
    fn round_trip_dense_compressed_dense(tiles in any_chunk()) {
        let compressed = dense(&tiles).compressed().unwrap();
        prop_assert!(matches!(compressed, Chunk::Compressed(_)));
        let back = compressed.decompressed().unwrap();
        prop_assert!(matches!(back, Chunk::Dense(_)));
        prop_assert_eq!(back.to_tiles().unwrap(), tiles.clone());
        prop_assert_eq!(codec::decode(&codec::encode(&tiles)).unwrap(), tiles);
    }

    #[test]
    fn hash_equal_across_forms(tiles in any_chunk(), single in any_tile()) {
        let d = dense(&tiles);
        let hash = d.content_hash().unwrap();
        prop_assert_eq!(d.compressed().unwrap().content_hash().unwrap(), hash);
        let uniform = Chunk::Uniform(single);
        let hash = uniform.content_hash().unwrap();
        prop_assert_eq!(dense(&[single; CHUNK_TILES]).content_hash().unwrap(), hash);
        prop_assert_eq!(uniform.compressed().unwrap().content_hash().unwrap(), hash);
    }

    #[test]
    fn different_tiles_different_hash(tiles in any_chunk(), index in 0..CHUNK_TILES, other in any_tile()) {
        prop_assume!(tiles[index] != other);
        let mut changed = tiles.clone();
        changed[index] = other;
        prop_assert_ne!(dense(&tiles).content_hash().unwrap(), dense(&changed).content_hash().unwrap());
    }
}
