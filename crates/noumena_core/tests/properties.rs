use noumena_core::{RngStreams, SimSeed, StateHasher};
use proptest::prelude::*;
use rand_core::Rng;

proptest! {
    #[test]
    fn streams_repeat_for_any_seed_and_label(seed: u64, label: String) {
        let streams = RngStreams::new(SimSeed(seed));
        let (mut a, mut b) = (streams.stream(&label), streams.stream(&label));
        for _ in 0..4 {
            prop_assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn hasher_equal_inputs_equal_outputs(values: Vec<u64>) {
        let hash = |vs: &[u64]| {
            let mut h = StateHasher::new();
            vs.iter().for_each(|v| h.write_u64(*v));
            h.finish()
        };
        prop_assert_eq!(hash(&values), hash(&values));
    }
}
