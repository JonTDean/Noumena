//! Roads, handcarts, powered vehicles, discrete rail block leases, routes, and commuting.

use super::super::{ColonyId, ReservationId, Revision, RouteId};
use crate::{Coord, EntityId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleMode {
    Handcart,
    RoadCargo,
    RoadPassenger,
    RailFreight,
    RailPassenger,
}

impl VehicleMode {
    /// Ticks required per tile (`validation.md` §2).
    #[must_use]
    pub const fn ticks_per_tile(self) -> u32 {
        match self {
            Self::Handcart => 60,
            Self::RoadCargo | Self::RoadPassenger => 15,
            Self::RailFreight | Self::RailPassenger => 6,
        }
    }

    #[must_use]
    pub const fn default_cargo_cap(self) -> u32 {
        match self {
            Self::Handcart => 100,
            Self::RoadCargo => 1000,
            Self::RoadPassenger => 100,
            Self::RailFreight => 2000,
            Self::RailPassenger => 200,
        }
    }

    #[must_use]
    pub const fn default_seat_cap(self) -> u16 {
        match self {
            Self::Handcart | Self::RoadCargo | Self::RailFreight => 0,
            Self::RoadPassenger => 8,
            Self::RailPassenger => 24,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleStateKind {
    Parked,
    Boarding,
    Loading,
    Traveling,
    WaitingSignal,
    Unloading,
    Stranded,
    Maintenance,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VehicleRecord {
    pub entity: EntityId,
    pub definition: String,
    pub colony: ColonyId,
    pub mode: VehicleMode,
    pub position: Coord,
    pub seat_capacity: u16,
    pub passengers: Vec<EntityId>,
    pub driver: Option<EntityId>,
    pub cargo_container: EntityId,
    pub fuel: u32,
    pub max_fuel: u32,
    pub route: Option<RouteId>,
    pub stop_index: usize,
    pub state: VehicleStateKind,
    pub dwell_ticks: u32,
    pub move_accum_ticks: u32,
    pub condition: u16,
    pub revision: Revision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteStop {
    pub position: Coord,
    pub dwell_ticks: u32,
    pub max_wait_ticks: u32,
    pub has_refuge: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteRecord {
    pub id: RouteId,
    pub colony: ColonyId,
    pub name: String,
    pub is_rail: bool,
    pub stops: Vec<RouteStop>,
    pub revision: Revision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockRequest {
    pub train: EntityId,
    pub occupied_block: u64,
    pub next_block: u64,
    pub has_clear_refuge: bool,
    pub tick: u64,
}

/// Discrete segment block lease protecting both occupied and committed ahead rail segments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockLease {
    pub id: ReservationId,
    pub train: EntityId,
    pub blocks: Vec<u64>,
    pub expires_tick: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitReservationRecord {
    pub id: ReservationId,
    pub vehicle: EntityId,
    pub holder: EntityId,
    pub seat_reserved: bool,
    pub cargo_reserved: u32,
    pub expires_tick: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JourneyLeg {
    Walk {
        from: Coord,
        to: Coord,
        ticks: u32,
    },
    Ride {
        route: RouteId,
        board: Coord,
        alight: Coord,
        ticks: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Journey {
    pub legs: Vec<JourneyLeg>,
    pub total_ticks: u32,
}
