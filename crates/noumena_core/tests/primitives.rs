use noumena_core::{RngStreams, SimSeed, SimTick, StateHash, StateHasher};
use rand_core::Rng;

/// First `next_u64()` of seed 42, stream "probe". Changing this changes every replay and
/// save; it needs a version-doc note.
const GOLDEN_PROBE_FIRST: u64 = 10_905_558_038_012_973_401;
/// Hash of writing `1u64` then `2u64`. Changing this changes every replay and save; it
/// needs a version-doc note.
const GOLDEN_HASH_1_2: u64 = 571_542_372_673_154_031;

fn first_eight(seed: u64, label: &str) -> Vec<u64> {
    let mut rng = RngStreams::new(SimSeed(seed)).stream(label);
    (0..8).map(|_| rng.next_u64()).collect()
}

fn hash_of(values: &[u64]) -> u64 {
    let mut hasher = StateHasher::new();
    for v in values {
        v.hash_state(&mut hasher);
    }
    hasher.finish()
}

#[test]
fn sim_tick_next_increments_by_one() {
    assert_eq!(SimTick(41).checked_next(), Some(SimTick(42)));
    assert_eq!(SimTick(u64::MAX).checked_next(), None);
}

#[test]
fn same_seed_and_label_give_identical_sequences() {
    assert_eq!(first_eight(42, "probe"), first_eight(42, "probe"));
}

#[test]
fn different_labels_give_different_sequences() {
    assert_ne!(first_eight(42, "probe"), first_eight(42, "weather"));
}

#[test]
fn different_seeds_give_different_sequences() {
    assert_ne!(first_eight(42, "probe"), first_eight(43, "probe"));
}

#[test]
fn stream_output_is_pinned() {
    assert_eq!(first_eight(42, "probe")[0], GOLDEN_PROBE_FIRST);
}

#[test]
fn state_hasher_is_order_sensitive() {
    assert_ne!(hash_of(&[1, 2]), hash_of(&[2, 1]));
}

#[test]
fn state_hasher_output_is_pinned() {
    assert_eq!(hash_of(&[1, 2]), GOLDEN_HASH_1_2);
    let mut by_tick = StateHasher::new();
    SimTick(1).hash_state(&mut by_tick);
    2u64.hash_state(&mut by_tick);
    assert_eq!(by_tick.finish(), GOLDEN_HASH_1_2);
}
