//! S10 scale settlement transit fixture: 20 road vehicles + 10 trains on active routes.

use noumena_base_rules::settlement::SettlementEngine;
use noumena_mod_sdk::{
    Coord,
    schema::settlement::{ColonyId, economy::VehicleMode},
};

pub(super) fn seed_transit(eng: &mut SettlementEngine, col: ColonyId) {
    let road = eng
        .economy
        .transit
        .create_route(
            col,
            "Town Loop".into(),
            vec![
                Coord {
                    x: 10,
                    y: 10,
                    z: 16,
                },
                Coord {
                    x: 60,
                    y: 10,
                    z: 16,
                },
            ],
            false,
        )
        .unwrap();
    let rail = eng
        .economy
        .transit
        .create_route(
            col,
            "Main Line".into(),
            vec![
                Coord {
                    x: 10,
                    y: 30,
                    z: 16,
                },
                Coord {
                    x: 90,
                    y: 30,
                    z: 16,
                },
            ],
            true,
        )
        .unwrap();
    for v in 0..30u64 {
        let is_train = v >= 20;
        let vid = eng.economy.transit.spawn_vehicle(
            col,
            if is_train {
                "noumena.base:train"
            } else {
                "noumena.base:truck"
            },
            if is_train {
                VehicleMode::RailFreight
            } else {
                VehicleMode::RoadCargo
            },
            Coord {
                x: 10 + (v as i32),
                y: if is_train { 30 } else { 10 },
                z: 16,
            },
            6000 + v,
            5000,
        );
        let vm = eng.economy.transit.vehicles.get_mut(&vid).unwrap();
        vm.route = Some(if is_train { rail.0 } else { road.0 });
        vm.stop_index = 1;
    }
}
