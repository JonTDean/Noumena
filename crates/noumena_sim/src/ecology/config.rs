use std::num::{NonZeroU16, NonZeroU32};

use bevy_ecs::prelude::Resource;
use noumena_core::StateHasher;
use noumena_mod_sdk::SpeciesId;

/// Stable name of the base plant species.
pub const MEADOW_GRASS: &str = "noumena.base:meadow_grass";
/// Stable name of the base animal species.
pub const MEADOW_GRAZER: &str = "noumena.base:meadow_grazer";

/// The IDs the base species have in the registry a world runs with. They are resolved by stable
/// name, never assumed to be a fixed number. The default is what the base package gives on its
/// own, which a test pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseSpecies {
    pub grass: SpeciesId,
    pub grazer: SpeciesId,
}

impl BaseSpecies {
    /// Resolves both base species through `species`, which maps a stable name to the ID of a
    /// registered species.
    pub fn resolve(species: impl Fn(&str) -> Option<u32>) -> Result<Self, String> {
        let id = |name| (species(name).map(SpeciesId)).ok_or(format!("{name} is not registered"));
        Ok(Self {
            grass: id(MEADOW_GRASS)?,
            grazer: id(MEADOW_GRAZER)?,
        })
    }
}

impl Default for BaseSpecies {
    fn default() -> Self {
        Self {
            grass: SpeciesId(GRASS_ID),
            grazer: SpeciesId(GRAZER_ID),
        }
    }
}

const GRASS_ID: u32 = 12;
const GRAZER_ID: u32 = 14;

/// Integer meadow grass species and habitat parameters. A grass plant occupies one tile.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct EcologyConfig {
    /// Width/depth of the initial habitat, in columns; validated during seeding (1..=512).
    pub habitat_side: u16,
    pub initial_animals: u32,
    pub animals_per_chunk: u16,
    pub initial_plants: u32,
    /// Carrying capacity per 32×32×16 chunk.
    pub plants_per_chunk: u16,
    /// Ticks between growth/spread decisions. Chunk phases stagger the batches.
    pub plant_interval: NonZeroU16,
    /// Ticks per edible biomass unit.
    pub growth_ticks: NonZeroU16,
    /// Maximum biomass units. At this size a plant can spread and spend half its biomass.
    pub mature_biomass: NonZeroU16,
    /// Lifespan in simulation ticks. Death is resolved on the first due update at or after it.
    pub lifespan: NonZeroU32,
}

impl Default for EcologyConfig {
    fn default() -> Self {
        noumena_save::ecology::Config::default()
            .try_into()
            .expect("valid format-2 defaults")
    }
}

impl EcologyConfig {
    pub(in crate::ecology) fn write_hash(&self, h: &mut StateHasher) {
        for n in [
            u64::from(self.habitat_side),
            self.initial_plants.into(),
            self.initial_animals.into(),
            self.animals_per_chunk.into(),
            self.plants_per_chunk.into(),
            self.plant_interval.get().into(),
            self.growth_ticks.get().into(),
            self.mature_biomass.get().into(),
            self.lifespan.get().into(),
        ] {
            h.write_u64(n);
        }
    }
}
