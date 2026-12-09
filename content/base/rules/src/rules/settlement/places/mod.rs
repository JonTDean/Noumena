//! Persistent usable buildings/furniture, room assignments, and access control (`T04`, `T06`).

mod buildings;
pub mod env;
pub mod rooms;

pub use buildings::BuildingData;
pub use env::step_environment;
pub use rooms::{CellKind, DEFAULT_REBUILD_BUDGET, RoomData, RoomIndex};

use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{
        ColonyId, Revision, RoomId, RuleError,
        places::{BuildingRecord, UseLease, UseRequest},
    },
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PlacesState {
    pub next_building_id: u64,
    pub next_lease_id: u64,
    pub buildings: BTreeMap<u64, BuildingData>,
    pub room_index: RoomIndex,
    pub exterior_temp_tenths_c: i16,
    /// Active use leases: `lease_id -> (actor, building, slot, expires_tick)`.
    pub leases: BTreeMap<u64, (u64, u64, u8, u64)>,
}

impl PlacesState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            exterior_temp_tenths_c: 200,
            ..Default::default()
        }
    }

    pub fn place_building(
        &mut self,
        colony: ColonyId,
        definition: &str,
        anchor: Coord,
        orientation: u8,
    ) -> u64 {
        self.next_building_id += 1;
        let id = self.next_building_id;
        let (slot_capacity, heat_tenths_c, light_level, noise_level, active) = match definition {
            "noumena.base:cot" => (1, 0, 0, 0, false),
            "noumena.base:double_bed" => (2, 0, 0, 0, false),
            "noumena.base:lantern" => (0, 5, 700, 0, true),
            "noumena.base:heater" => (0, 45, 250, 40, true),
            "noumena.base:furnace" | "noumena.base:assembler" | "noumena.base:generator" => {
                (1, 55, 200, 620, false)
            }
            _ => (1, 0, 0, 80, false),
        };
        self.buildings.insert(
            id,
            BuildingData {
                id,
                definition: definition.to_owned(),
                colony: colony.0,
                anchor: [anchor.x, anchor.y, anchor.z],
                orientation,
                slot_capacity,
                assigned_pawns: Vec::new(),
                public_access: true,
                allowed_pawns: Vec::new(),
                condition: 1000,
                heat_tenths_c,
                light_level,
                noise_level,
                active,
                revision: 1,
            },
        );
        id
    }

    /// Assigns a pawn to a bed/furniture slot, enforcing exact slot capacity (`1` cot / `2` double).
    pub fn assign_bed(
        &mut self,
        building: EntityId,
        pawn: EntityId,
    ) -> Result<Revision, RuleError> {
        let b = self
            .buildings
            .get_mut(&building.get())
            .ok_or(RuleError::NotFound)?;
        if b.assigned_pawns.contains(&pawn.get()) {
            return Ok(Revision(b.revision));
        }
        if b.assigned_pawns.len() >= usize::from(b.slot_capacity) {
            return Err(RuleError::Occupied);
        }
        b.assigned_pawns.push(pawn.get());
        b.revision += 1;
        Ok(Revision(b.revision))
    }

    /// Checks whether `pawn` is permitted to use `building` (private lock vs. public dormitory).
    #[must_use]
    pub fn can_access(&self, building: EntityId, pawn: EntityId) -> bool {
        let Some(b) = self.buildings.get(&building.get()) else {
            return false;
        };
        b.public_access
            || b.assigned_pawns.contains(&pawn.get())
            || b.allowed_pawns.contains(&pawn.get())
    }

    pub fn set_access(
        &mut self,
        target: EntityId,
        public: bool,
        allowed: &[EntityId],
    ) -> Result<Revision, RuleError> {
        let b = self
            .buildings
            .get_mut(&target.get())
            .ok_or(RuleError::NotFound)?;
        b.public_access = public;
        b.allowed_pawns = allowed.iter().map(|e| e.get()).collect();
        b.revision += 1;
        Ok(Revision(b.revision))
    }

    pub fn assign_room_use(&mut self, room: RoomId, use_def: String) -> Result<(), RuleError> {
        let r = self
            .room_index
            .rooms
            .get_mut(&room.0)
            .ok_or(RuleError::NotFound)?;
        r.assigned_use = Some(use_def);
        if r.status == 2 {
            r.status = 0;
        }
        Ok(())
    }

    pub fn reserve_use(&mut self, req: &UseRequest) -> Result<UseLease, RuleError> {
        let b = self
            .buildings
            .get(&req.object.get())
            .ok_or(RuleError::NotFound)?;
        if b.revision != req.expected_revision.0 {
            return Err(RuleError::StaleRevision);
        }
        if !self.can_access(req.object, req.actor) {
            return Err(RuleError::NoAccess);
        }
        if req.slot >= b.slot_capacity {
            return Err(RuleError::Occupied);
        }
        let busy = self.leases.values().any(|&(_, bid, slot, exp)| {
            bid == req.object.get() && slot == req.slot && exp > req.tick
        });
        if busy {
            return Err(RuleError::Occupied);
        }
        self.next_lease_id += 1;
        let exp = req.tick + 600;
        self.leases.insert(
            self.next_lease_id,
            (req.actor.get(), req.object.get(), req.slot, exp),
        );
        Ok(UseLease {
            id: noumena_mod_sdk::schema::settlement::ReservationId(self.next_lease_id),
            actor: req.actor,
            object: req.object,
            slot: req.slot,
            expires_tick: exp,
        })
    }

    #[must_use]
    pub fn sdk_buildings(&self) -> Vec<BuildingRecord> {
        self.buildings.values().map(BuildingData::to_sdk).collect()
    }
}
