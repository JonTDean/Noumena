use noumena_mod_sdk::{
    Chunk, Coord, EntityId, FaultCode,
    schema::{
        Draw, decode_draws, decode_footprint, encode_draws, encode_footprint, footprint_wire_len,
    },
};
#[test]
fn footprints_are_canonical_and_bounded_before_allocation() {
    assert_eq!(decode_footprint(b"NF01\0\0\0\0").unwrap(), []);
    let a = Chunk { x: -4, y: 1, z: 6 };
    let b = Chunk { x: 0, y: 0, z: 0 };
    let bytes = encode_footprint(&[a, b]).unwrap();
    assert_eq!(footprint_wire_len(2), bytes.len());
    assert_eq!(footprint_wire_len(0), encode_footprint(&[]).unwrap().len());
    assert_eq!(decode_footprint(&bytes).unwrap(), [a, b]);
    assert!(encode_footprint(&[b, a]).is_err());
    let mut duplicate = bytes;
    duplicate[20..].copy_from_slice(
        &[
            (-4i32).to_le_bytes(),
            1i32.to_le_bytes(),
            6i32.to_le_bytes(),
        ]
        .concat(),
    );
    assert!(decode_footprint(&duplicate).is_err());
    assert_eq!(
        decode_footprint(b"NF01\xff\xff\xff\xff").unwrap_err().code,
        FaultCode::Limit
    );
}
#[test]
fn draw_publication_checks_frame_length_and_entity_ids() {
    let draw = Draw {
        entity: EntityId::new(55).unwrap(),
        position: Coord { x: 11, y: -9, z: 1 },
        appearance: 257,
        rgba: 0x334455ff,
        frame: 2,
    };
    let mut bytes = encode_draws(&[draw]).unwrap();
    assert_eq!(decode_draws(&bytes).unwrap(), [draw]);
    bytes[8..16].fill(0);
    assert_eq!(decode_draws(&bytes).unwrap_err().code, FaultCode::InvalidId);
    assert!(decode_draws(&bytes[..8]).is_err());
    assert!(decode_draws(b"ND01\0\0\0\0\0").is_err());
}
