//! Roads, handcarts, powered vehicles, discrete rail block leases & commuting (`T22`–`T25`).

mod blocks;
mod movement;

use noumena_mod_sdk::{
    Coord,
    schema::settlement::{
        ColonyId, RouteId, RuleError,
        economy::{VehicleMode, VehicleStateKind},
    },
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RouteStopData {
    pub position: [i32; 3],
    pub dwell_ticks: u32,
    pub max_wait_ticks: u32,
    pub has_refuge: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RouteData {
    pub id: u64,
    pub colony: u64,
    pub name: String,
    pub is_rail: bool,
    pub stops: Vec<RouteStopData>,
    pub revision: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VehicleData {
    pub id: u64,
    pub definition: String,
    pub colony: u64,
    pub mode: u8,
    pub position: [i32; 3],
    pub seat_capacity: u16,
    pub passengers: Vec<u64>,
    pub driver: Option<u64>,
    pub cargo_container: u64,
    pub fuel: u32,
    pub max_fuel: u32,
    pub route: Option<u64>,
    pub stop_index: usize,
    pub state: u8,
    pub dwell_ticks: u32,
    pub move_accum: u32,
    pub occupied_block: Option<u64>,
    pub ahead_block: Option<u64>,
    pub revision: u64,
}

impl VehicleData {
    #[must_use]
    pub const fn mode_enum(&self) -> VehicleMode {
        match self.mode {
            0 => VehicleMode::Handcart,
            1 => VehicleMode::RoadCargo,
            2 => VehicleMode::RoadPassenger,
            3 => VehicleMode::RailFreight,
            _ => VehicleMode::RailPassenger,
        }
    }

    #[must_use]
    pub const fn state_enum(&self) -> VehicleStateKind {
        match self.state {
            0 => VehicleStateKind::Parked,
            1 => VehicleStateKind::Boarding,
            2 => VehicleStateKind::Loading,
            3 => VehicleStateKind::Traveling,
            4 => VehicleStateKind::WaitingSignal,
            5 => VehicleStateKind::Unloading,
            6 => VehicleStateKind::Stranded,
            _ => VehicleStateKind::Maintenance,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TransitState {
    pub next_route_id: u64,
    pub next_vehicle_id: u64,
    pub next_block_lease: u64,
    pub road_tiles: BTreeSet<[i32; 3]>,
    pub rail_blocks: BTreeMap<u64, [i32; 3]>,
    /// Block occupancy: `block_id -> train_entity_id` (occupied + committed ahead segment).
    pub block_holders: BTreeMap<u64, u64>,
    pub routes: BTreeMap<u64, RouteData>,
    pub vehicles: BTreeMap<u64, VehicleData>,
}

impl TransitState {
    pub fn create_route(
        &mut self,
        colony: ColonyId,
        name: String,
        stops: Vec<Coord>,
        is_rail: bool,
    ) -> Result<RouteId, RuleError> {
        if stops.len() < 2 {
            return Err(RuleError::NoRoute);
        }
        self.next_route_id += 1;
        let id = self.next_route_id;
        self.routes.insert(
            id,
            RouteData {
                id,
                colony: colony.0,
                name,
                is_rail,
                stops: stops
                    .into_iter()
                    .map(|c| RouteStopData {
                        position: [c.x, c.y, c.z],
                        dwell_ticks: 600,
                        max_wait_ticks: 3000,
                        has_refuge: true,
                    })
                    .collect(),
                revision: 1,
            },
        );
        Ok(RouteId(id))
    }

    pub fn spawn_vehicle(
        &mut self,
        colony: ColonyId,
        definition: &str,
        mode: VehicleMode,
        pos: Coord,
        cargo_container: u64,
        fuel: u32,
    ) -> u64 {
        self.next_vehicle_id += 1;
        let id = self.next_vehicle_id;
        let mode_code = match mode {
            VehicleMode::Handcart => 0,
            VehicleMode::RoadCargo => 1,
            VehicleMode::RoadPassenger => 2,
            VehicleMode::RailFreight => 3,
            VehicleMode::RailPassenger => 4,
        };
        self.vehicles.insert(
            id,
            VehicleData {
                id,
                definition: definition.to_owned(),
                colony: colony.0,
                mode: mode_code,
                position: [pos.x, pos.y, pos.z],
                seat_capacity: mode.default_seat_cap(),
                passengers: Vec::new(),
                driver: None,
                cargo_container,
                fuel,
                max_fuel: fuel.max(100),
                route: None,
                stop_index: 0,
                state: 0,
                dwell_ticks: 0,
                move_accum: 0,
                occupied_block: None,
                ahead_block: None,
                revision: 1,
            },
        );
        id
    }
}
