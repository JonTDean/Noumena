//! Command dispatch routing for [`SettlementEngine`].

use super::{SettlementEngine, people};
use noumena_mod_sdk::schema::settlement::{CommandEnvelope, RuleError, SettlementCommand};

impl SettlementEngine {
    pub(super) fn dispatch_command(&mut self, env: &CommandEnvelope) -> Result<(), RuleError> {
        let tick = self.tick;
        match &env.command {
            SettlementCommand::AssignRoomUse { room, use_def } => {
                self.places.assign_room_use(*room, use_def.clone())
            }
            SettlementCommand::AssignBed { building, pawn } => {
                self.places.assign_bed(*building, *pawn).map(|_| ())
            }
            SettlementCommand::SetAccess {
                target,
                public,
                allowed,
            } => self
                .places
                .set_access(*target, *public, allowed)
                .map(|_| ()),
            SettlementCommand::PlaceBuilding {
                definition,
                anchor,
                orientation,
            } => {
                self.places
                    .place_building(env.colony, definition, *anchor, *orientation);
                Ok(())
            }
            SettlementCommand::AcceptPartnership { a, b } => {
                self.people.accept_partnership(a.get(), b.get(), tick)
            }
            SettlementCommand::EndPartnership { a, b } => {
                self.people.end_partnership(a.get(), b.get(), tick)
            }
            SettlementCommand::AcceptMembership { pawn, institution } => {
                self.people.accept_membership(pawn.get(), institution.get())
            }
            SettlementCommand::AcceptRecruit {
                candidate_name,
                calling,
                household,
            } => self
                .people
                .accept_recruit(env.colony, candidate_name, *calling, household.get())
                .map(|_| ()),
            SettlementCommand::AcceptAdoption {
                child,
                guardian,
                household,
            } => self
                .people
                .accept_adoption(child.get(), guardian.get(), household.get(), tick),
            SettlementCommand::SelectSuccessor { pawn } => self.people.select_successor(pawn.get()),
            SettlementCommand::SelectResearch { project_def } => {
                let res = self
                    .people
                    .research
                    .entry(env.colony.0)
                    .or_insert_with(|| people::ResearchData::base_tree(env.colony));
                res.select_project(project_def)
            }
            SettlementCommand::SetPowerPriority { node, priority } => {
                self.economy.power.set_priority(node.get(), *priority)
            }
            SettlementCommand::CreateRoute {
                name,
                stops,
                is_rail,
            } => self
                .economy
                .transit
                .create_route(env.colony, name.clone(), stops.clone(), *is_rail)
                .map(|_| ()),
            SettlementCommand::BoardVehicle { vehicle, pawn } => {
                self.economy.transit.board_passenger(vehicle.get(), *pawn)
            }
            SettlementCommand::DisembarkVehicle { vehicle, pawn } => self
                .economy
                .transit
                .disembark_passenger(vehicle.get(), *pawn)
                .map(|_| ()),
            SettlementCommand::TowVehicle {
                vehicle,
                destination,
            } => self
                .economy
                .transit
                .tow_vehicle(vehicle.get(), *destination),
            _ => Ok(()),
        }
    }
}
