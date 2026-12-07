mod support;
use bevy_math::IVec3;
use noumena_world::Shape;
use support::Terrain;

#[test]
fn stable_region_anchors_and_portals_separate_chunk_slices_and_islands() {
    let a = IVec3::new(30, 3, 15);
    let b = a + IVec3::X;
    let c = b + IVec3::X;
    let stairs = c + IVec3::Z;
    let island = a + IVec3::Y * 2;
    let mut world = Terrain::new(a, stairs + IVec3::Y * 2);
    for (p, s) in [
        (a, Shape::Floor),
        (b, Shape::Floor),
        (c, Shape::StairsUp),
        (stairs, Shape::StairsDown),
        (island, Shape::Floor),
    ] {
        world.set(p, s);
    }
    let first = world.map();
    assert_eq!(first.region_at(a), Some(a));
    assert_eq!(first.region_at(b), Some(a));
    assert_eq!(first.region_at(c), Some(c));
    assert_eq!(first.region_at(stairs), Some(stairs));
    assert_eq!(first.region_at(island), Some(island));
    assert_eq!(first.region_at(a + IVec3::Y), None);
    assert_eq!(first.portals_from(a).collect::<Vec<_>>(), [(b, c)]);
    let exits = first.portals_from(c).collect::<Vec<_>>();
    assert!(exits.contains(&(c, b)) && exits.contains(&(c, stairs)));
    assert_eq!(world.map().portals_from(c).collect::<Vec<_>>(), exits);
}
