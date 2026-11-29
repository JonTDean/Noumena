use std::num::{NonZeroU16, NonZeroU32};

use bevy_ecs::prelude::Resource;
use noumena_core::StateHasher;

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
        Self {
            habitat_side: 32,
            initial_animals: 16,
            animals_per_chunk: 32,
            initial_plants: 96,
            plants_per_chunk: 256,
            plant_interval: NonZeroU16::new(64).unwrap(),
            growth_ticks: NonZeroU16::new(4).unwrap(),
            mature_biomass: NonZeroU16::new(32).unwrap(),
            lifespan: NonZeroU32::new(6144).unwrap(),
        }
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
