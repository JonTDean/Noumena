//! Vehicle route stepping, safe towing, and deterministic commuter journey planning (`S08`).

use super::TransitState;
use noumena_mod_sdk::{
    Coord,
    schema::settlement::{
        RouteId, RuleError,
        economy::{Journey, JourneyLeg, VehicleMode, VehicleStateKind},
    },
};

impl TransitState {
    /// Steps one vehicle along its route with per-segment fuel check, safe stranding, and max dwell (`S08`).
    pub fn step_vehicle(
        &mut self,
        vehicle_id: u64,
        dt: u32,
    ) -> Result<VehicleStateKind, RuleError> {
        let Some(v) = self.vehicles.get(&vehicle_id).cloned() else {
            return Err(RuleError::NotFound);
        };
        let Some(rid) = v.route else {
            return Ok(v.state_enum());
        };
        let Some(route) = self.routes.get(&rid).cloned() else {
            return Err(RuleError::NoRoute);
        };
        if route.stops.is_empty() {
            return Err(RuleError::NoRoute);
        }
        let target = route.stops[v.stop_index % route.stops.len()].position;
        if v.position == target {
            let dwell = v.dwell_ticks.saturating_add(dt);
            let limit = route.stops[v.stop_index % route.stops.len()].max_wait_ticks;
            if let Some(vm) = self.vehicles.get_mut(&vehicle_id) {
                if dwell >= limit.min(600) {
                    vm.stop_index = (vm.stop_index + 1) % route.stops.len();
                    vm.dwell_ticks = 0;
                    vm.state = 3; // Traveling
                } else {
                    vm.dwell_ticks = dwell;
                    vm.state = 1; // Boarding/Dwell
                }
            }
            return Ok(self.vehicles[&vehicle_id].state_enum());
        }
        // Fuel check before committing next segment (powered road/rail vehicles).
        let needs_fuel = !matches!(v.mode_enum(), VehicleMode::Handcart);
        let tpt = v.mode_enum().ticks_per_tile();
        let accum = v.move_accum + dt;
        let steps = accum / tpt;
        if steps == 0 {
            if let Some(vm) = self.vehicles.get_mut(&vehicle_id) {
                vm.move_accum = accum;
            }
            return Ok(VehicleStateKind::Traveling);
        }
        if needs_fuel && v.fuel == 0 {
            if let Some(vm) = self.vehicles.get_mut(&vehicle_id) {
                vm.state = 6; // Stranded safely
            }
            return Err(RuleError::NoFuel);
        }
        let mut pos = v.position;
        for _ in 0..steps {
            if pos[0] < target[0] {
                pos[0] += 1;
            } else if pos[0] > target[0] {
                pos[0] -= 1;
            } else if pos[1] < target[1] {
                pos[1] += 1;
            } else if pos[1] > target[1] {
                pos[1] -= 1;
            } else {
                break;
            }
        }
        if let Some(vm) = self.vehicles.get_mut(&vehicle_id) {
            vm.position = pos;
            vm.move_accum = accum % tpt;
            if needs_fuel {
                vm.fuel = vm.fuel.saturating_sub(1);
            }
            vm.state = if pos == target { 5 } else { 3 };
            vm.revision += 1;
        }
        Ok(self.vehicles[&vehicle_id].state_enum())
    }

    /// Tows a stranded vehicle safely to `destination`, keeping all cargo & passengers intact (`S08`).
    pub fn tow_vehicle(&mut self, vehicle_id: u64, destination: Coord) -> Result<(), RuleError> {
        let v = self
            .vehicles
            .get_mut(&vehicle_id)
            .ok_or(RuleError::NotFound)?;
        v.position = [destination.x, destination.y, destination.z];
        v.state = 0; // Parked
        v.revision += 1;
        Ok(())
    }

    /// Plans a deterministic multi-leg commuter journey (walking fallback or walk+ride+walk).
    #[must_use]
    pub fn plan_journey(&self, origin: Coord, dest: Coord) -> Journey {
        let walk_dist = ((dest.x - origin.x).abs() + (dest.y - origin.y).abs()) as u32;
        let walk_ticks = walk_dist * 60;
        let mut best = Journey {
            legs: vec![JourneyLeg::Walk {
                from: origin,
                to: dest,
                ticks: walk_ticks,
            }],
            total_ticks: walk_ticks,
        };
        for route in self.routes.values() {
            if route.stops.len() < 2 {
                continue;
            }
            let board = Coord {
                x: route.stops[0].position[0],
                y: route.stops[0].position[1],
                z: route.stops[0].position[2],
            };
            let alight = Coord {
                x: route.stops[1].position[0],
                y: route.stops[1].position[1],
                z: route.stops[1].position[2],
            };
            let d1 = ((board.x - origin.x).abs() + (board.y - origin.y).abs()) as u32 * 60;
            let ride_tpt = if route.is_rail { 6 } else { 15 };
            let d2 = ((alight.x - board.x).abs() + (alight.y - board.y).abs()) as u32 * ride_tpt;
            let d3 = ((dest.x - alight.x).abs() + (dest.y - alight.y).abs()) as u32 * 60;
            let total = d1 + d2 + d3;
            if total < best.total_ticks {
                best = Journey {
                    legs: vec![
                        JourneyLeg::Walk {
                            from: origin,
                            to: board,
                            ticks: d1,
                        },
                        JourneyLeg::Ride {
                            route: RouteId(route.id),
                            board,
                            alight,
                            ticks: d2,
                        },
                        JourneyLeg::Walk {
                            from: alight,
                            to: dest,
                            ticks: d3,
                        },
                    ],
                    total_ticks: total,
                };
            }
        }
        best
    }
}
