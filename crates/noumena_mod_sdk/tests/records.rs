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
fn truncated_length_preserves_entity_error_priority() {
    for (id, expected) in [(0u64, FaultCode::InvalidId), (7, FaultCode::Malformed)] {
        for length_bytes in 0..4 {
            let mut bytes = frame(1);
            bytes.extend(id.to_le_bytes());
            bytes.extend_from_slice(&[0; 4][..length_bytes]);
            assert_eq!(Records::decode(&bytes).unwrap_err().code, expected);
        }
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

#[test]
fn first_page_uses_zero_only_as_an_exclusive_cursor() {
    use noumena_mod_sdk::{Bounds, Coord, Query};
    assert!(EntityId::new(0).is_err());
    let mut query = Query {
        component: ComponentId(0),
        after: EntityId::START,
        limit: 4096,
        due: Some(0),
        bounds: None,
    };
    assert_eq!(query.after.get(), 0);
    assert!(query.validate().is_ok());
    for limit in [0, 4097, u32::MAX] {
        query.limit = limit;
        assert!(query.validate().is_err());
    }
    query.limit = 1;
    query.bounds = Some(Bounds {
        min: Coord { x: 1, y: 0, z: -2 },
        max: Coord { x: 1, y: 2, z: 0 },
    });
    assert!(query.validate().is_err());
}

#[test]
fn spatial_pages_include_the_first_entity_and_exclude_a_present_cursor() {
    use noumena_mod_sdk::{Bounds, Coord, Membership, SpatialQuery};
    use std::{collections::BTreeSet, ops::Bound::Unbounded};
    let first = EntityId::new(1).unwrap();
    let second = EntityId::new(2).unwrap();
    let ids = BTreeSet::from([first, second]);
    let center = Coord { x: 0, y: 0, z: 0 };
    let mut query = SpatialQuery {
        component: ComponentId(0),
        bounds: Bounds {
            min: center,
            max: Coord { x: 1, y: 1, z: 1 },
        },
        center,
        radius: 1,
        membership: Membership::All,
        after: None,
        limit: 1,
    };
    assert_eq!(
        ids.range((query.after_bound().unwrap(), Unbounded)).next(),
        Some(&first)
    );
    query.after = Some(first);
    assert_eq!(
        ids.range((query.after_bound().unwrap(), Unbounded)).next(),
        Some(&second)
    );
    query.after = Some(EntityId::START);
    assert_eq!(query.after_bound().unwrap_err().code, FaultCode::InvalidId);
}

#[test]
fn bounds_include_their_minimum_and_exclude_their_maximum_on_every_axis() {
    use noumena_mod_sdk::{Bounds, Coord};
    let (min, max) = (Coord { x: -2, y: 0, z: 3 }, Coord { x: 1, y: 4, z: 5 });
    let bounds = Bounds { min, max };
    assert!(bounds.contains(min));
    let last = Coord {
        x: max.x - 1,
        y: max.y - 1,
        z: max.z - 1,
    };
    assert!(bounds.contains(last));
    // One step past either edge, on any one axis, falls outside.
    let axes: [fn(&mut Coord) -> &mut i32; 3] = [|c| &mut c.x, |c| &mut c.y, |c| &mut c.z];
    for axis in axes {
        let (mut below, mut beyond) = (min, last);
        *axis(&mut below) -= 1;
        *axis(&mut beyond) += 1;
        assert!(!bounds.contains(below) && !bounds.contains(beyond));
    }
}
