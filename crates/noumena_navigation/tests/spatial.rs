use bevy_math::IVec3;
use noumena_navigation::SpatialIndex;

#[test]
fn moves_reindex_once_and_queries_are_sorted_by_id() {
    let mut index = SpatialIndex::default();
    let center = IVec3::new(-1, 31, 15);
    for (id, offset) in [(7, IVec3::X), (4, IVec3::Z), (5, IVec3::Y), (2, IVec3::ONE)] {
        index.insert(id, center + offset);
    }
    assert_eq!(index.near(center, 1), [4, 5, 7]);
    assert!(index.move_to(7, center + IVec3::X * 64));
    index.insert(5, center);
    assert_eq!(index.near(center, 1), [4, 5]);
    assert_eq!(index.near(center, 0), [5]);
    assert!(index.remove(4));
    assert!(!index.move_to(4, center));
    assert!(!index.remove(4));
    assert_eq!(index.near(center, 2), [2, 5]);
}

#[test]
fn extreme_radius_and_coordinate_differences_do_not_overflow() {
    let mut index = SpatialIndex::default();
    index.insert(1, IVec3::splat(i32::MAX));
    index.insert(2, IVec3::splat(i32::MIN));
    index.insert(3, IVec3::new(i32::MIN, i32::MIN, i32::MAX));
    assert_eq!(index.near(IVec3::splat(i32::MAX), u32::MAX), [1]);
    assert_eq!(index.near(IVec3::splat(i32::MIN), u32::MAX), [2, 3]);
}
