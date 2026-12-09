//! S08 (freight, commuting, rail block safety, safe stranding, and towing).

use noumena_base_rules::settlement::SettlementEngine;
use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{
        ColonyId, RuleError,
        economy::{BlockRequest, VehicleMode},
    },
};

#[test]
fn s08_freight_commuting_rail_blocks_stranding_and_towing() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    let route = eng
        .economy
        .transit
        .create_route(
            col,
            "Ore Express".into(),
            vec![
                Coord {
                    x: 10,
                    y: 10,
                    z: 16,
                },
                Coord {
                    x: 40,
                    y: 10,
                    z: 16,
                },
            ],
            true,
        )
        .unwrap();

    // Commuter plans multi-leg walk+rail+walk journey faster than walking.
    let journey = eng.economy.transit.plan_journey(
        Coord { x: 8, y: 10, z: 16 },
        Coord {
            x: 42,
            y: 10,
            z: 16,
        },
    );
    assert_eq!(journey.legs.len(), 3);
    assert!(journey.total_ticks < 34 * 60);

    // Rail block safety: opposing train blocked; no-refuge dispatch rejected; occupied rail removal rejected.
    let t1 = eng.economy.transit.spawn_vehicle(
        col,
        "noumena.base:train",
        VehicleMode::RailPassenger,
        Coord {
            x: 10,
            y: 10,
            z: 16,
        },
        500,
        2,
    );
    let t2 = eng.economy.transit.spawn_vehicle(
        col,
        "noumena.base:train",
        VehicleMode::RailFreight,
        Coord {
            x: 40,
            y: 10,
            z: 16,
        },
        501,
        10,
    );
    assert_eq!(
        eng.economy.transit.reserve_blocks(&BlockRequest {
            train: EntityId::new(t1).expect("non-zero entity id"),
            occupied_block: 1,
            next_block: 2,
            has_clear_refuge: false,
            tick: 1,
        }),
        Err(RuleError::NoRoute)
    );
    eng.economy
        .transit
        .reserve_blocks(&BlockRequest {
            train: EntityId::new(t1).expect("non-zero entity id"),
            occupied_block: 1,
            next_block: 2,
            has_clear_refuge: true,
            tick: 1,
        })
        .unwrap();
    assert_eq!(
        eng.economy.transit.reserve_blocks(&BlockRequest {
            train: EntityId::new(t2).expect("non-zero entity id"),
            occupied_block: 3,
            next_block: 2,
            has_clear_refuge: true,
            tick: 1,
        }),
        Err(RuleError::Occupied)
    );
    assert_eq!(
        eng.economy.transit.remove_rail_block(2),
        Err(RuleError::Occupied)
    );

    // Board passenger, run out of fuel -> safe stranding, tow preserves passenger safely.
    eng.economy.transit.vehicles.get_mut(&t1).unwrap().route = Some(route.0);
    eng.economy
        .transit
        .vehicles
        .get_mut(&t1)
        .unwrap()
        .stop_index = 1;
    eng.economy
        .transit
        .board_passenger(t1, EntityId::new(77).expect("non-zero entity id"))
        .unwrap();
    assert!(eng.economy.transit.step_vehicle(t1, 6).is_ok());
    assert!(eng.economy.transit.step_vehicle(t1, 6).is_ok());
    assert_eq!(
        eng.economy.transit.step_vehicle(t1, 6),
        Err(RuleError::NoFuel)
    );
    eng.economy
        .transit
        .tow_vehicle(
            t1,
            Coord {
                x: 10,
                y: 10,
                z: 16,
            },
        )
        .unwrap();
    assert!(eng.economy.transit.vehicles[&t1].passengers.contains(&77));
    let disembark = eng
        .economy
        .transit
        .disembark_passenger(t1, EntityId::new(77).expect("non-zero entity id"))
        .unwrap();
    assert_eq!(
        disembark,
        Coord {
            x: 10,
            y: 10,
            z: 16
        }
    );
}
