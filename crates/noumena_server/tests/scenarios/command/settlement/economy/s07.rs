//! S07 (factory power conservation, scarcity, escrow refund, and noise comfort).

use noumena_base_rules::settlement::{
    SettlementEngine,
    economy::power::PowerNodeData,
    places::{CellKind, DEFAULT_REBUILD_BUDGET, step_environment},
};
use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{
        ColonyId, RuleError,
        economy::{LotLocation, RecipeStateKind},
    },
};

#[test]
fn s07_factory_power_scarcity_escrow_refund_and_noise_comfort() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    let out_box = eng.economy.add_container(
        col,
        Coord {
            x: 20,
            y: 20,
            z: 16,
        },
        50,
        false,
        Vec::new(),
    );
    eng.economy.seed_lot(
        "noumena.base:ore",
        10,
        LotLocation::Container(EntityId::new(out_box).expect("non-zero entity id")),
    );
    eng.economy.seed_lot(
        "noumena.base:fuel",
        10,
        LotLocation::Container(EntityId::new(out_box).expect("non-zero entity id")),
    );

    // Power network: 250W generator + 100Wh battery + 200W furnace (prio 1) + 200W assembler (prio 2).
    eng.economy.power.add_node(PowerNodeData {
        entity: 10,
        network_id: 1,
        kind: 0,
        capacity: 250,
        stored: 0,
        max_storage: 0,
        priority: 1,
        condition: 1000,
        fueled: true,
        powered_last_tick: true,
    });
    eng.economy.power.add_node(PowerNodeData {
        entity: 11,
        network_id: 1,
        kind: 2,
        capacity: 100,
        stored: 50,
        max_storage: 100,
        priority: 1,
        condition: 1000,
        fueled: true,
        powered_last_tick: true,
    });
    eng.economy.power.add_node(PowerNodeData {
        entity: 12,
        network_id: 1,
        kind: 1,
        capacity: 200,
        stored: 0,
        max_storage: 0,
        priority: 1,
        condition: 1000,
        fueled: true,
        powered_last_tick: false,
    });
    eng.economy.power.add_node(PowerNodeData {
        entity: 13,
        network_id: 1,
        kind: 1,
        capacity: 200,
        stored: 0,
        max_storage: 0,
        priority: 2,
        condition: 1000,
        fueled: true,
        powered_last_tick: false,
    });

    // Strict energy conservation: furnace (200W) runs, assembler curtailed (only 50W gen + 50W batt < 200W), surplus 50W charges battery to 100.
    let alloc = eng.economy.power.step_networks().unwrap();
    assert!(eng.economy.power.is_powered(12));
    assert!(!eng.economy.power.is_powered(13));
    assert_eq!(alloc.battery_charged, 50);
    assert_eq!(eng.economy.power.nodes[&11].stored, 100);

    // Locked research recipe rejected before unlock, accepted once unlocked; cancel refunds escrow only (not operating energy).
    assert_eq!(
        eng.economy
            .queue_recipe(12, out_box, "noumena.base:ingot", 1, false, &[]),
        Err(RuleError::NoAccess)
    );
    let oid = eng
        .economy
        .queue_recipe(
            12,
            out_box,
            "noumena.base:ingot",
            1,
            false,
            &["noumena.base:metallurgy".into()],
        )
        .unwrap();
    assert_eq!(
        eng.economy.step_recipe_order(oid, 100, true, 5).unwrap(),
        RecipeStateKind::Working
    );
    assert_eq!(eng.economy.orders[&oid].operating_energy_spent, 20_000);
    let refunded = eng.economy.cancel_recipe(oid, out_box).unwrap();
    assert_eq!(refunded, 3, "2 ore + 1 fuel refunded");
    assert_eq!(eng.economy.orders[&oid].operating_energy_spent, 20_000);

    // Removing generator immediately invalidates power to furnace.
    assert!(eng.economy.power.remove_node(10));
    assert!(!eng.economy.power.is_powered(12));

    // Active furnace beside bedroom lowers bedroom comfort via noise & heat.
    for x in 0..=4 {
        for y in 0..=4 {
            let wall = x == 0 || x == 4 || y == 0 || y == 4;
            eng.places.room_index.set_cell(
                (x, y, 16),
                if wall { CellKind::Wall } else { CellKind::Open },
            );
            if !wall {
                eng.places.room_index.set_roof((x, y, 16), true);
            }
        }
    }
    let fid =
        eng.places
            .place_building(col, "noumena.base:furnace", Coord { x: 5, y: 2, z: 16 }, 0);
    let b0 = eng.places.sdk_buildings();
    eng.places.room_index.rebuild(&b0, DEFAULT_REBUILD_BUDGET);
    let rid = eng.places.room_index.tile_to_room[&(2, 2, 16)];
    step_environment(&mut eng.places.room_index, &b0, 200);
    let quiet_comfort = eng.places.room_index.rooms[&rid].comfort;
    eng.places.buildings.get_mut(&fid).unwrap().active = true;
    let b1 = eng.places.sdk_buildings();
    step_environment(&mut eng.places.room_index, &b1, 200);
    assert!(eng.places.room_index.rooms[&rid].noise > 0);
    assert!(eng.places.room_index.rooms[&rid].comfort < quiet_comfort);
}
