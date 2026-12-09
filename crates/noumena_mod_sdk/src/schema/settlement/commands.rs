//! Command envelopes, results, and all 31 authoritative `SettlementCommand` variants (`contracts.md` §8).

use super::{ColonyId, ReasonCode, RequestId, Revision, RoomId, RouteId, SessionId};
use crate::{Coord, EntityId};

/// Authenticated, idempotent, revision-checked player command envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandEnvelope {
    pub session: SessionId,
    pub request: RequestId,
    pub colony: ColonyId,
    pub expected_revision: Option<Revision>,
    pub command: SettlementCommand,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandOutcome {
    Applied,
    Rejected(ReasonCode),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandResult {
    pub request: RequestId,
    pub applied_tick: u64,
    pub revision: Revision,
    pub outcome: CommandOutcome,
}

/// All 31 v0.5 settlement commands using stable IDs and typed arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettlementCommand {
    AssignRoomUse {
        room: RoomId,
        use_def: String,
    },
    AssignBed {
        building: EntityId,
        pawn: EntityId,
    },
    SetHousehold {
        pawn: EntityId,
        household: EntityId,
    },
    SetAccess {
        target: EntityId,
        public: bool,
        allowed: Vec<EntityId>,
    },
    SetWorkPolicy {
        pawn: EntityId,
        category: String,
        priority: u8,
    },
    SetSchedule {
        pawn: EntityId,
        block_hour: u8,
        activity: String,
    },
    AcceptPartnership {
        a: EntityId,
        b: EntityId,
    },
    EndPartnership {
        a: EntityId,
        b: EntityId,
    },
    AcceptMembership {
        pawn: EntityId,
        institution: EntityId,
    },
    SetInstitutionRole {
        pawn: EntityId,
        institution: EntityId,
        role: String,
    },
    AuthorizeProject {
        institution: EntityId,
        project_def: String,
    },
    AcceptRecruit {
        candidate_name: String,
        calling: u8,
        household: EntityId,
    },
    AcceptAdoption {
        child: EntityId,
        guardian: EntityId,
        household: EntityId,
    },
    AssignGuardian {
        child: EntityId,
        guardian: EntityId,
    },
    SelectSuccessor {
        pawn: EntityId,
    },
    SetTreatment {
        patient: EntityId,
        caregiver: EntityId,
        bed: Option<EntityId>,
    },
    AssignMentor {
        mentor: EntityId,
        student: EntityId,
        classroom: Option<RoomId>,
    },
    SetStoragePolicy {
        container: EntityId,
        allowed_defs: Vec<String>,
        target_qty: u32,
    },
    QueueRecipe {
        station: EntityId,
        recipe_def: String,
        target_count: u32,
        stock_mode: bool,
    },
    CancelRecipe {
        order_id: u64,
    },
    SetStockTarget {
        container: EntityId,
        item_def: String,
        target_qty: u32,
    },
    SelectResearch {
        project_def: String,
    },
    PlaceBuilding {
        definition: String,
        anchor: Coord,
        orientation: u8,
    },
    DeconstructBuilding {
        building: EntityId,
    },
    SetPowerPriority {
        node: EntityId,
        priority: u8,
    },
    ScheduleRepair {
        building: EntityId,
    },
    CreateRoute {
        name: String,
        stops: Vec<Coord>,
        is_rail: bool,
    },
    EditRoute {
        route: RouteId,
        stops: Vec<Coord>,
    },
    AssignVehicle {
        vehicle: EntityId,
        route: RouteId,
        driver: Option<EntityId>,
    },
    BoardVehicle {
        vehicle: EntityId,
        pawn: EntityId,
    },
    DisembarkVehicle {
        vehicle: EntityId,
        pawn: EntityId,
    },
    TowVehicle {
        vehicle: EntityId,
        destination: Coord,
    },
}
