//! S02 (usable homes, rooms, beds, roofs, doors, stairs, and access control).

use noumena_base_rules::settlement::{
    SettlementEngine,
    places::{CellKind, DEFAULT_REBUILD_BUDGET},
};
use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{
        ColonyId, RoomId, RuleError,
        places::{RoomStatus, assess_room},
    },
};

fn build_enclosed_room(eng: &mut SettlementEngine, x0: i32, x1: i32, y0: i32, y1: i32, z: i32) {
    for x in x0..=x1 {
        for y in y0..=y1 {
            let wall = x == x0 || x == x1 || y == y0 || y == y1;
            let kind = if wall { CellKind::Wall } else { CellKind::Open };
            eng.places.room_index.set_cell((x, y, z), kind);
            if !wall {
                eng.places.room_index.set_roof((x, y, z), true);
            }
        }
    }
}

#[test]
fn s02_homes_are_usable_spaces_rooms_beds_roofs_doors_and_access() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    build_enclosed_room(&mut eng, 0, 6, 0, 6, 16);
    build_enclosed_room(&mut eng, 0, 6, 0, 6, 17);
    // Door on ground floor + vertical stair connecting level 16 <-> 17.
    eng.places
        .room_index
        .set_cell((3, 0, 16), CellKind::Door { open: false });
    eng.places
        .room_index
        .set_cell((1, 1, 16), CellKind::Stair { to_z: 17 });
    eng.places
        .room_index
        .set_cell((1, 1, 17), CellKind::Stair { to_z: 16 });

    let cot = eng
        .places
        .place_building(col, "noumena.base:cot", Coord { x: 2, y: 2, z: 17 }, 0);
    let dbl = eng.places.place_building(
        col,
        "noumena.base:double_bed",
        Coord { x: 4, y: 2, z: 17 },
        0,
    );
    let lantern =
        eng.places
            .place_building(col, "noumena.base:lantern", Coord { x: 3, y: 3, z: 17 }, 0);
    let b = eng.places.sdk_buildings();
    eng.places.room_index.rebuild(&b, DEFAULT_REBUILD_BUDGET);

    // Upstairs reachability via stair portal.
    assert!(eng.places.room_index.can_reach((3, 1, 16), (2, 2, 17), 512));

    // Single bed capacity 1, double bed capacity 2, 3rd rejected.
    assert!(
        eng.places
            .assign_bed(
                EntityId::new(cot).expect("non-zero entity id"),
                EntityId::new(1).expect("non-zero entity id")
            )
            .is_ok()
    );
    assert_eq!(
        eng.places.assign_bed(
            EntityId::new(cot).expect("non-zero entity id"),
            EntityId::new(2).expect("non-zero entity id")
        ),
        Err(RuleError::Occupied)
    );
    assert!(
        eng.places
            .assign_bed(
                EntityId::new(dbl).expect("non-zero entity id"),
                EntityId::new(2).expect("non-zero entity id")
            )
            .is_ok()
    );
    assert!(
        eng.places
            .assign_bed(
                EntityId::new(dbl).expect("non-zero entity id"),
                EntityId::new(3).expect("non-zero entity id")
            )
            .is_ok()
    );
    assert_eq!(
        eng.places.assign_bed(
            EntityId::new(dbl).expect("non-zero entity id"),
            EntityId::new(4).expect("non-zero entity id")
        ),
        Err(RuleError::Occupied)
    );

    // Opening door preserves Room ID.
    let rid_before = eng.places.room_index.tile_to_room[&(3, 3, 16)];
    eng.places
        .room_index
        .set_cell((3, 0, 16), CellKind::Door { open: true });
    assert_eq!(eng.places.room_index.tile_to_room[&(3, 3, 16)], rid_before);

    // Removing roof reduces shelter & habitability comfort.
    let up_rid = eng.places.room_index.tile_to_room[&(3, 3, 17)];
    let before_comfort =
        assess_room(&eng.places.room_index.rooms[&up_rid].to_sdk(), &b, &[]).comfort;
    eng.places.room_index.set_roof((3, 3, 17), false);
    assert!(!eng.places.room_index.rooms[&up_rid].sheltered);
    let after_comfort =
        assess_room(&eng.places.room_index.rooms[&up_rid].to_sdk(), &b, &[]).comfort;
    assert!(after_comfort < before_comfort);

    // Wall split keeps lowest room ID on one side and allocates a new room ID on the other.
    eng.places
        .assign_room_use(RoomId(rid_before), "bedroom".into())
        .unwrap();
    for y in 1..6 {
        eng.places.room_index.set_cell((3, y, 16), CellKind::Wall);
    }
    eng.places.room_index.rebuild(&b, DEFAULT_REBUILD_BUDGET);
    let left_id = eng.places.room_index.tile_to_room[&(2, 2, 16)];
    let right_id = eng.places.room_index.tile_to_room[&(4, 2, 16)];
    assert_ne!(left_id, right_id);
    assert!(left_id == rid_before || right_id == rid_before);
    assert_eq!(
        eng.places.room_index.rooms[&left_id].to_sdk().status,
        RoomStatus::Settled
    );

    // Private access lock vs. public dormitory fallback.
    eng.places
        .set_access(
            EntityId::new(cot).expect("non-zero entity id"),
            false,
            &[EntityId::new(1).expect("non-zero entity id")],
        )
        .unwrap();
    assert!(eng.places.can_access(
        EntityId::new(cot).expect("non-zero entity id"),
        EntityId::new(1).expect("non-zero entity id")
    ));
    assert!(!eng.places.can_access(
        EntityId::new(cot).expect("non-zero entity id"),
        EntityId::new(9).expect("non-zero entity id")
    ));
    assert!(eng.places.can_access(
        EntityId::new(lantern).expect("non-zero entity id"),
        EntityId::new(9).expect("non-zero entity id")
    ));
}
