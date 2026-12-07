//! The meadow grazer's profile: how a grazer is founded, paced, fed, rested and bred.
use super::{GRAZER, Parameters};
use noumena_mod_sdk::{HostResult, schema::Profile};
use std::num::{NonZeroU16, NonZeroU32};

/// How a grazer lives. Hunger and fatigue rise a unit a tick; age, a tick a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct GrazerProfile {
    /// A founder's hunger.
    pub founder_hunger: u32,
    /// A founder's age is its phase modulo this.
    pub founder_age_period: NonZeroU32,
    /// A founder may first bear young this many ticks after founding, plus its phase modulo
    /// `founder_reproduction_period`.
    pub founder_reproduction_minimum: u32,
    pub founder_reproduction_period: NonZeroU32,
    /// Ticks between a grazer's updates in a chunk in view, and in one out of view.
    pub active_interval: NonZeroU32,
    pub background_interval: NonZeroU32,
    /// A grazer dies at its first update at or past this age, or this hunger.
    pub lifespan: NonZeroU32,
    pub starvation_hunger: NonZeroU32,
    /// A grazer seeks food from this hunger, among plants within `food_radius` tiles, finding
    /// a path with at most `path_node_budget` nodes.
    pub forage_hunger: u32,
    pub food_radius: u8,
    pub path_node_budget: u32,
    /// A bite takes a unit of biomass per this much hunger, rounded up, at most `meal_maximum`
    /// units; each unit eaten takes as much hunger away.
    pub hunger_per_biomass: NonZeroU32,
    pub meal_maximum: NonZeroU16,
    /// A grazer rests from this fatigue until it has none, recovering this much a tick.
    pub rest_fatigue: NonZeroU32,
    pub rest_recovery_rate: NonZeroU32,
    /// A grazer bears young on a meal of at least `reproduction_meal` units, once it is
    /// `reproduction_age` old, its hunger and fatigue at most their maximums, and its wait over.
    pub reproduction_meal: u16,
    pub reproduction_age: u32,
    pub reproduction_hunger_maximum: u32,
    pub reproduction_fatigue_maximum: u32,
    /// Ticks a parent waits before bearing again, and the young before bearing at all.
    pub reproduction_interval: u32,
    /// Hunger bearing young costs the parent, and the hunger the young starts with.
    pub reproduction_hunger_cost: u32,
    pub offspring_hunger: u32,
}

impl GrazerProfile {
    const NAMES: &[&str] = &[
        "founder_hunger",
        "founder_age_period",
        "founder_reproduction_minimum",
        "founder_reproduction_period",
        "active_interval",
        "background_interval",
        "lifespan",
        "starvation_hunger",
        "forage_hunger",
        "food_radius",
        "path_node_budget",
        "hunger_per_biomass",
        "meal_maximum",
        "rest_fatigue",
        "rest_recovery_rate",
        "reproduction_meal",
        "reproduction_age",
        "reproduction_hunger_maximum",
        "reproduction_fatigue_maximum",
        "reproduction_interval",
        "reproduction_hunger_cost",
        "offspring_hunger",
    ];

    /// Reads `profile`, which must be [`GRAZER`].
    pub fn read(profile: &Profile) -> HostResult<Self> {
        let p = Parameters::of(profile, GRAZER, Self::NAMES)?;
        let path_node_budget: u32 = p.get("path_node_budget")?;
        if path_node_budget as usize > noumena_mod_sdk::abi::MAX_PATH_NODES {
            return Err(p.error(
                "path_node_budget",
                &format!("exceeds {}", noumena_mod_sdk::abi::MAX_PATH_NODES),
            ));
        }
        Ok(Self {
            founder_hunger: p.get("founder_hunger")?,
            founder_age_period: p.positive::<u32, _>("founder_age_period")?,
            founder_reproduction_minimum: p.get("founder_reproduction_minimum")?,
            founder_reproduction_period: p.positive::<u32, _>("founder_reproduction_period")?,
            active_interval: p.positive::<u32, _>("active_interval")?,
            background_interval: p.positive::<u32, _>("background_interval")?,
            lifespan: p.positive::<u32, _>("lifespan")?,
            starvation_hunger: p.positive::<u32, _>("starvation_hunger")?,
            forage_hunger: p.get("forage_hunger")?,
            food_radius: p.get("food_radius")?,
            path_node_budget,
            hunger_per_biomass: p.positive::<u32, _>("hunger_per_biomass")?,
            meal_maximum: p.positive::<u16, _>("meal_maximum")?,
            rest_fatigue: p.positive::<u32, _>("rest_fatigue")?,
            rest_recovery_rate: p.positive::<u32, _>("rest_recovery_rate")?,
            reproduction_meal: p.get("reproduction_meal")?,
            reproduction_age: p.get("reproduction_age")?,
            reproduction_hunger_maximum: p.get("reproduction_hunger_maximum")?,
            reproduction_fatigue_maximum: p.get("reproduction_fatigue_maximum")?,
            reproduction_interval: p.get("reproduction_interval")?,
            reproduction_hunger_cost: p.get("reproduction_hunger_cost")?,
            offspring_hunger: p.get("offspring_hunger")?,
        })
    }
}
