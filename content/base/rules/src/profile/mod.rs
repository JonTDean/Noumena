//! The base rule profiles: each species names one and gives its parameters, read here by name
//! into typed values. A parameter missing, unknown, out of its type's range, or zero where it
//! divides, paces or would end or halt a life at once is the profile's error, `Malformed`.
mod catalog;
pub use catalog::Catalog;
mod grazer;
#[cfg(test)]
mod tests;

pub use grazer::GrazerProfile;

use noumena_mod_sdk::{FaultCode, HostError, HostResult, schema::Profile};
use std::num::{NonZeroU16, NonZeroU32};

/// The profile meadow grass names, and every plant that grows as it does.
pub const GRASS: &str = "noumena.base:meadow_grass";
/// The profile the meadow grazer names, and every animal that lives as it does.
pub const GRAZER: &str = "noumena.base:meadow_grazer";

/// How a grass grows, spreads and dies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct GrassProfile {
    /// Ticks between a plant's growth and spread decisions; chunk phases stagger them.
    pub plant_interval: NonZeroU16,
    /// Ticks per unit of edible biomass.
    pub growth_ticks: NonZeroU16,
    /// The most biomass a plant holds. At it, a plant spreads, spending half, rounded up.
    pub mature_biomass: NonZeroU16,
    /// Ticks a plant lives; it dies at its first update at or after.
    pub lifespan: NonZeroU32,
    /// Biomass a new plant starts with, at most `mature_biomass`.
    pub offspring_biomass: u16,
}

impl GrassProfile {
    const NAMES: &[&str] = &[
        "plant_interval",
        "growth_ticks",
        "mature_biomass",
        "lifespan",
        "offspring_biomass",
    ];

    /// Reads `profile`, which must be [`GRASS`].
    pub fn read(profile: &Profile) -> HostResult<Self> {
        let p = Parameters::of(profile, GRASS, Self::NAMES)?;
        let grass = Self {
            plant_interval: p.positive::<u16, _>("plant_interval")?,
            growth_ticks: p.positive::<u16, _>("growth_ticks")?,
            mature_biomass: p.positive::<u16, _>("mature_biomass")?,
            lifespan: p.positive::<u32, _>("lifespan")?,
            offspring_biomass: p.get("offspring_biomass")?,
        };
        if grass.offspring_biomass > grass.mature_biomass.get() {
            return Err(p.error("offspring_biomass", "exceeds mature_biomass"));
        }
        Ok(grass)
    }
}

/// A profile's parameters, looked up by name.
struct Parameters<'a>(&'a Profile);

impl<'a> Parameters<'a> {
    /// `profile`'s parameters, if it is the profile `name` and gives only parameters in `names`.
    fn of(profile: &'a Profile, name: &str, names: &[&str]) -> HostResult<Self> {
        let p = Self(profile);
        if profile.name != name {
            let message = format!("profile {} is not {name}", profile.name);
            return Err(HostError::new(FaultCode::Malformed, message));
        }
        match profile
            .parameters
            .iter()
            .find(|(n, _)| !names.contains(&&**n))
        {
            Some((unknown, _)) => Err(p.error(unknown, "is unknown")),
            None => Ok(p),
        }
    }

    fn get<T: TryFrom<i64>>(&self, name: &str) -> HostResult<T> {
        let found = self.0.parameters.iter().find(|(n, _)| n == name);
        let value = found.ok_or_else(|| self.error(name, "is missing"))?.1;
        T::try_from(value).map_err(|_| self.error(name, "is out of range"))
    }

    /// A parameter that must not be zero, read as `P` and then checked.
    fn positive<P: TryFrom<i64>, N: TryFrom<P>>(&self, name: &str) -> HostResult<N> {
        let value = self.get::<P>(name)?;
        N::try_from(value).map_err(|_| self.error(name, "must be positive"))
    }

    fn error(&self, name: &str, why: &str) -> HostError {
        let message = format!("{} parameter {name} {why}", self.0.name);
        HostError::new(FaultCode::Malformed, message)
    }
}
