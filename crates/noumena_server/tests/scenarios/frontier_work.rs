use std::cell::Cell;
use std::collections::BTreeSet;

use bevy_math::IVec3;
use noumena_world::WorldConfig;

use super::{Frontier, Region, Slice};

thread_local! {
    static CANDIDATES: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn record_candidate() {
    CANDIDATES.set(CANDIDATES.get() + 1);
}

#[test]
fn one_tile_pan_does_not_revisit_pending_slice_candidates() {
    let config = WorldConfig::default();
    let max = IVec3::new(128, 128, 32);
    let original = Region::clip(IVec3::ZERO, max, &config).unwrap().0;
    let shifted = Region::clip(IVec3::X, max, &config).unwrap().0;
    let mut frontier = Frontier::default();
    frontier.set_region(Some(original));
    let sent: BTreeSet<_> = (0..128).map(|_| frontier.next().unwrap()).collect();
    assert_eq!(sent.len(), 128);

    CANDIDATES.set(0);
    assert!(!frontier.set_region(Some(shifted)));
    assert_eq!(
        CANDIDATES.get(),
        0,
        "retargeting selected pending candidates"
    );

    // Twice each axis distance to the shifted view's centre, squared.
    let distance = |s: Slice| {
        (64 * s.x + 31 - 128).pow(2) + (64 * s.y + 31 - 127).pow(2) + (2 * s.level - 31).pow(2)
    };
    let mut expected: Vec<_> = (0..32)
        .flat_map(|level| (0..4).flat_map(move |y| (0..4).map(move |x| Slice { level, y, x })))
        .filter(|slice| !sent.contains(slice))
        .map(distance)
        .collect();
    expected.sort_unstable();
    let actual: Vec<_> = (0..64).map(|_| frontier.next().unwrap()).collect();
    assert!(actual.iter().all(|slice| !sent.contains(slice)));
    assert_eq!(actual.iter().copied().collect::<BTreeSet<_>>().len(), 64);
    assert_eq!(
        actual.into_iter().map(distance).collect::<Vec<_>>(),
        expected[..64]
    );
    assert_eq!(CANDIDATES.get(), 64, "one selection per full slice");
}
