//! v0.5 Living Settlements Places schemas: persistent buildings/furniture, use leases, rooms.

pub mod room;

pub use room::{RoomEnvironment, RoomRecord, RoomStatus, RoomUse, Suitability, assess_room};

use super::{ColonyId, ReservationId, Revision};
use crate::{Coord, EntityId};

/// Persistent usable building or furniture entity (`contracts.md` §3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingRecord {
    pub entity: EntityId,
    pub definition: String,
    pub colony: ColonyId,
    pub anchor: Coord,
    pub orientation: u8,
    pub footprint: Vec<Coord>,
    pub access_points: Vec<Coord>,
    /// Bed/slot capacity (`1` for cot, `2` for double bed, etc.).
    pub slot_capacity: u8,
    pub assigned_pawns: Vec<EntityId>,
    pub public_access: bool,
    pub allowed_pawns: Vec<EntityId>,
    /// `0..=1000` condition; `0` needs repair before use.
    pub condition: u16,
    /// Heat output in tenths Celsius contributed to its enclosing room when active.
    pub heat_tenths_c: i16,
    /// Light contribution (`0..=1000`) within its room when active.
    pub light_level: u16,
    /// Noise contribution (`0..=1000`) when running.
    pub noise_level: u16,
    pub active: bool,
    pub revision: Revision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseRequest {
    pub actor: EntityId,
    pub object: EntityId,
    pub slot: u8,
    pub tick: u64,
    pub expected_revision: Revision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseLease {
    pub id: ReservationId,
    pub actor: EntityId,
    pub object: EntityId,
    pub slot: u8,
    pub expires_tick: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerrainDelta {
    pub changed: Vec<Coord>,
    pub old_revision: Revision,
    pub new_revision: Revision,
}
