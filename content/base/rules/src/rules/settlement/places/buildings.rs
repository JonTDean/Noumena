//! Serialized building/furniture records and SDK projections for settlement Places.

use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{ColonyId, Revision, places::BuildingRecord},
};
use serde::{Deserialize, Serialize};

/// Serialized persistent building/furniture state inside the settlement Places domain.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildingData {
    pub id: u64,
    pub definition: String,
    pub colony: u64,
    pub anchor: [i32; 3],
    pub orientation: u8,
    pub slot_capacity: u8,
    pub assigned_pawns: Vec<u64>,
    pub public_access: bool,
    pub allowed_pawns: Vec<u64>,
    pub condition: u16,
    pub heat_tenths_c: i16,
    pub light_level: u16,
    pub noise_level: u16,
    pub active: bool,
    pub revision: u64,
}

impl BuildingData {
    #[must_use]
    pub fn to_sdk(&self) -> BuildingRecord {
        let anchor = Coord {
            x: self.anchor[0],
            y: self.anchor[1],
            z: self.anchor[2],
        };
        BuildingRecord {
            entity: EntityId::new(self.id).expect("non-zero entity id"),
            definition: self.definition.clone(),
            colony: ColonyId(self.colony),
            anchor,
            orientation: self.orientation,
            footprint: vec![anchor],
            access_points: vec![anchor],
            slot_capacity: self.slot_capacity,
            assigned_pawns: self
                .assigned_pawns
                .iter()
                .copied()
                .filter_map(|id| EntityId::new(id).ok())
                .collect(),
            public_access: self.public_access,
            allowed_pawns: self
                .allowed_pawns
                .iter()
                .copied()
                .filter_map(|id| EntityId::new(id).ok())
                .collect(),
            condition: self.condition,
            heat_tenths_c: self.heat_tenths_c,
            light_level: self.light_level,
            noise_level: self.noise_level,
            active: self.active,
            revision: Revision(self.revision),
        }
    }
}
