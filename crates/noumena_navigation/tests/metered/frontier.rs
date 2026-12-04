//! A search queues no region its budget could never expand, and answers at every budget as it
//! did when it queued every region it found.
use super::support::Terrain;
use bevy_math::IVec3;
use noumena_navigation::PathError;
use noumena_world::Shape;

/// A comb: a column of floor at x = 31, one region, and single floor tiles across the chunk
/// boundary at x = 32 on every other row, each its own region linked to the column alone; and
/// a floor tile no step reaches. The column's start, its teeth, and the lone tile.
fn comb(teeth: i32) -> (Terrain, IVec3, Vec<IVec3>, IVec3) {
    let rows = 2 * teeth - 1;
    let mut world = Terrain::new(IVec3::new(30, 4, 0), IVec3::new(35, 4 + rows, 1));
    for y in 4..4 + rows {
        world.set(IVec3::new(31, y, 1), Shape::Floor);
    }
    let teeth: Vec<_> = (0..teeth).map(|t| IVec3::new(32, 4 + 2 * t, 1)).collect();
    for &tooth in &teeth {
        world.set(tooth, Shape::Floor);
    }
    let lone = IVec3::new(34, 4, 1);
    world.set(lone, Shape::Floor);
    (world, IVec3::new(31, 4, 1), teeth, lone)
}

#[test]
fn a_search_answers_as_before_at_every_budget_with_a_frontier_wider_than_it() {
    let (mut world, start, teeth, lone) = comb(12);
    let map = world.map();
    let exceeded = |budget| (Err(PathError::BudgetExceeded), budget);
    // The last tooth is the last region the column's expansion finds.
    let goal = *teeth.last().unwrap();
    let (route, work) = map.search(start, goal, usize::MAX);
    assert_eq!(route.as_ref().map(|r| r.last()), Ok(Some(&goal)));
    assert!(
        work > teeth.len(),
        "the column and every tooth are expanded"
    );
    for budget in 0..work {
        assert_eq!(
            map.search(start, goal, budget),
            exceeded(budget),
            "{budget}"
        );
    }
    assert_eq!(map.search(start, goal, work), (route, work));
    // No route to the lone tile: the column and every tooth are expanded first.
    let reached = 1 + teeth.len();
    assert_eq!(
        map.search(start, lone, usize::MAX),
        (Err(PathError::NoRoute), reached)
    );
    for budget in 0..reached {
        assert_eq!(
            map.search(start, lone, budget),
            exceeded(budget),
            "{budget}"
        );
    }
    assert_eq!(
        map.search(start, lone, reached),
        (Err(PathError::NoRoute), reached)
    );
}
