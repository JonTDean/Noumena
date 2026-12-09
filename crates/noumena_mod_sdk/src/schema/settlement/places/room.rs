//! Room records, environmental habitability (temp, light, noise, comfort), and suitability.

use super::super::{Revision, RoomId};
use super::BuildingRecord;
use crate::{Coord, EntityId};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RoomStatus {
    #[default]
    Settled,
    Rebuilding,
    NeedsReview,
    Exterior,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoomUse {
    pub definition: String,
    pub public_fallback: bool,
}

/// Environmental metrics stored in integer units (`contracts.md` §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoomEnvironment {
    /// Tenths Celsius (`200` = 20.0°C, comfortable `160..=260`).
    pub temp_tenths_c: i16,
    /// `0..=1000` (`1000` = full daylight or well-lit fixture).
    pub light: u16,
    /// `0..=1000` (machinery noise with distance falloff).
    pub noise: u16,
    /// `0..=1000` aggregate habitability comfort.
    pub comfort: u16,
}

impl Default for RoomEnvironment {
    fn default() -> Self {
        Self {
            temp_tenths_c: 200,
            light: 500,
            noise: 0,
            comfort: 750,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomRecord {
    pub id: RoomId,
    pub level: i32,
    pub region_revision: Revision,
    pub tiles: Vec<Coord>,
    pub sheltered: bool,
    pub status: RoomStatus,
    pub assigned_use: Option<RoomUse>,
    pub assigned_household: Option<EntityId>,
    pub assigned_pawns: Vec<EntityId>,
    pub public_access: bool,
    pub environment: RoomEnvironment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suitability {
    pub suitable: bool,
    pub comfort: u16,
    pub missing_requirements: Vec<String>,
}

/// Evaluates room suitability and comfort (`0..=1000`) from shelter, temperature, light, noise,
/// and required furniture definitions.
#[must_use]
pub fn assess_room(
    room: &RoomRecord,
    buildings: &[BuildingRecord],
    required_defs: &[&str],
) -> Suitability {
    let mut missing = Vec::new();
    if !room.sheltered {
        missing.push("noumena.base:roof_shelter".into());
    }
    for &req in required_defs {
        if !buildings
            .iter()
            .any(|b| b.definition == req && b.condition > 0)
        {
            missing.push(req.to_owned());
        }
    }
    let env = room.environment;
    let temp_penalty = if (160..=260).contains(&env.temp_tenths_c) {
        0u16
    } else {
        let dist = if env.temp_tenths_c < 160 {
            160 - env.temp_tenths_c
        } else {
            env.temp_tenths_c - 260
        };
        (dist as u16).saturating_mul(4).min(500)
    };
    let noise_penalty = (env.noise / 2).min(400);
    let light_bonus = if env.light >= 300 { 100 } else { 0 };
    let shelter_penalty = if room.sheltered { 0 } else { 300 };
    let comfort = (800u16 + light_bonus)
        .saturating_sub(temp_penalty)
        .saturating_sub(noise_penalty)
        .saturating_sub(shelter_penalty)
        .min(1000);
    Suitability {
        suitable: missing.is_empty() && room.status == RoomStatus::Settled,
        comfort,
        missing_requirements: missing,
    }
}
