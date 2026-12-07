//! Whether a batch staged a tile in a domain, read from its edits or its tiles, whichever are
//! fewer, and seeing either way an edit at a corner and none just past it.
use super::*;
use std::cell::Cell;

/// The domain from (1, 1, 1) to (2, 2, 2): eight tiles.
const LO: IVec3 = IVec3::ONE;
const HI: IVec3 = IVec3::splat(2);

/// Whether `edits` edits, each at `at`, stage a tile in the domain, and how many of its tiles
/// were looked at.
fn staged_in(edits: usize, at: IVec3) -> (bool, usize) {
    let bounds = Bounds {
        min: coord(LO),
        max: coord(HI + IVec3::ONE),
    };
    let list = vec![(coord(at), 0); edits];
    let looked = Cell::new(0);
    let staged_at = |position: Coord| {
        looked.set(looked.get() + 1);
        position == coord(at)
    };
    let unstaged = unstaged((&list, &staged_at), bounds, (LO, HI));
    (!unstaged, looked.get())
}

#[test]
fn a_staged_tile_at_either_corner_is_in_the_domain_and_one_past_it_is_not() {
    // One edit, fewer than the domain's tiles, and nine, more.
    for edits in [1, 9] {
        for corner in [LO, HI] {
            assert!(staged_in(edits, corner).0, "{edits} edits at {corner}");
        }
        for past in [LO - IVec3::X, LO - IVec3::Y, LO - IVec3::Z, HI + IVec3::X] {
            assert!(!staged_in(edits, past).0, "{edits} edits at {past}");
        }
        for past in [HI + IVec3::Y, HI + IVec3::Z] {
            assert!(!staged_in(edits, past).0, "{edits} edits at {past}");
        }
    }
}

#[test]
fn the_fewer_of_the_edits_and_the_tiles_are_looked_at() {
    assert_eq!(staged_in(1, LO), (true, 0), "the edit alone");
    let away = LO + IVec3::X * 5;
    assert_eq!(staged_in(8, away), (false, 0), "as many edits as tiles");
    assert_eq!(staged_in(9, away), (false, 8), "the tiles, at most");
}
