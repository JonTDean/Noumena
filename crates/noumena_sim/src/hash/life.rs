use bevy_math::IVec3;
use noumena_core::StateHasher;

/// Stream a record in its original field order, in one update of the streaming hash.
pub(crate) fn record<const N: usize>(
    hash: &mut StateHasher,
    id: u64,
    species: u8,
    p: IVec3,
    fields: [u64; N],
) {
    const {
        assert!(N <= 6);
    }
    let mut bytes = [0u8; 21 + 6 * 8];
    bytes[..8].copy_from_slice(&id.to_le_bytes());
    bytes[8] = species;
    for (slot, axis) in bytes[9..21].chunks_exact_mut(4).zip(p.to_array()) {
        slot.copy_from_slice(&axis.to_le_bytes());
    }
    for (slot, field) in bytes[21..].chunks_exact_mut(8).zip(fields) {
        slot.copy_from_slice(&field.to_le_bytes());
    }
    hash.write_bytes(&bytes[..21 + 8 * N]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_retains_the_scalar_hash_stream() {
        fn check<const N: usize>(fields: [u64; N]) {
            let mut packed = StateHasher::new();
            let mut scalar = StateHasher::new();
            // Multiple records exercise partial and full hash stripes.
            for id in 1..100 {
                let p = IVec3::new(-3, id as i32, 70000);
                record(&mut packed, id, 2, p, fields);
                scalar.write_u64(id);
                scalar.write_bytes(&[2]);
                for v in p.to_array() {
                    scalar.write_bytes(&v.to_le_bytes());
                }
                for field in fields {
                    scalar.write_u64(field);
                }
                assert_eq!(packed.finish(), scalar.finish());
            }
        }
        check([0, 1, u64::MAX, 3, 4]);
        check([8, 9, 10, 0, 1 << 40, u64::MAX]);
    }
}
