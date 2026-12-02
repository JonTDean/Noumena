use bevy_math::IVec3;
use noumena_core::StateHasher;

/// Stream a record in its original field order, in one update of the streaming hash.
pub(crate) fn record<const N: usize>(
    hash: &mut StateHasher,
    id: u64,
    species: u32,
    p: IVec3,
    fields: [u64; N],
) {
    const {
        assert!(N <= 6);
    }
    let mut bytes = [0u8; 24 + 6 * 8];
    bytes[..8].copy_from_slice(&id.to_le_bytes());
    bytes[8..12].copy_from_slice(&species.to_le_bytes());
    bytes[12..24].copy_from_slice(p.to_array().map(i32::to_le_bytes).as_flattened());
    bytes[24..24 + 8 * N].copy_from_slice(fields.map(u64::to_le_bytes).as_flattened());
    hash.write_bytes(&bytes[..24 + 8 * N]);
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
                scalar.write_bytes(&2u32.to_le_bytes());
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

    #[test]
    fn species_above_255_hash_apart_from_their_low_byte() {
        let hash = |species| {
            let mut h = StateHasher::new();
            record(&mut h, 1, species, IVec3::ZERO, [0]);
            h.finish()
        };
        assert_ne!(hash(300), hash(300 % 256));
        assert_ne!(hash(1 << 24), hash(0));
    }
}
