use noumena_mod_sdk::{
    ComponentId, EntityId, FaultCode,
    abi::{Record, Records, encode_records},
};

fn frame(count: u32) -> Vec<u8> {
    let mut bytes = b"NQ01".to_vec();
    for value in [0u32, 1, count] {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

fn append(bytes: &mut Vec<u8>, id: u64, payload: &[u8]) {
    bytes.extend(id.to_le_bytes());
    bytes.extend((payload.len() as u32).to_le_bytes());
    bytes.extend(payload);
}

#[test]
fn canonical_empty_single_and_full_page() {
    for count in [0, 1, 4096] {
        let mut fixture = frame(count);
        let mut expected = Vec::new();
        for id in 1..=u64::from(count) {
            append(&mut fixture, id, &[0xab, 0xcd]);
            expected.push(Record {
                entity: EntityId::new(id).unwrap(),
                payload: &[0xab, 0xcd],
            });
        }
        let records = Records::decode(&fixture).unwrap();
        assert_eq!((records.component, records.version), (ComponentId(0), 1));
        assert_eq!(records.iter().collect::<Vec<_>>(), expected);
        assert_eq!(
            encode_records(ComponentId(0), 1, &expected).unwrap(),
            fixture
        );
    }
}

#[test]
fn rejects_truncation_trailing_bytes_and_invalid_identity_or_order() {
    let mut good = frame(1);
    append(&mut good, 12, &[3, 5]);
    for end in 0..good.len() {
        assert!(Records::decode(&good[..end]).is_err());
    }
    good.push(0);
    assert!(Records::decode(&good).is_err());
    for ids in [[0, 2], [2, 1], [2, 2]] {
        let mut bad = frame(2);
        for id in ids {
            append(&mut bad, id, &[]);
        }
        assert!(Records::decode(&bad).is_err());
    }
}

#[test]
fn oversized_count_rejected_even_without_a_body_and_lengths_cannot_wrap() {
    for count in [4097, u32::MAX] {
        assert_eq!(
            Records::decode(&frame(count)).unwrap_err().code,
            FaultCode::Limit
        );
    }
    let mut bad = frame(1);
    bad.extend(1u64.to_le_bytes());
    bad.extend(u32::MAX.to_le_bytes());
    assert!(Records::decode(&bad).is_err());
    assert!(Records::decode(&vec![0; 4 * 1024 * 1024 + 1]).is_err());
}
