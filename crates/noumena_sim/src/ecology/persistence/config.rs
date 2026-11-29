use super::{EcologyConfig, disk};

impl From<&EcologyConfig> for disk::Config {
    fn from(c: &EcologyConfig) -> Self {
        Self {
            habitat_side: c.habitat_side,
            initial_plants: c.initial_plants,
            initial_animals: c.initial_animals,
            plants_per_chunk: c.plants_per_chunk,
            animals_per_chunk: c.animals_per_chunk,
            plant_interval: c.plant_interval.get(),
            growth_ticks: c.growth_ticks.get(),
            mature_biomass: c.mature_biomass.get(),
            lifespan: c.lifespan.get(),
        }
    }
}

impl TryFrom<disk::Config> for EcologyConfig {
    type Error = &'static str;
    fn try_from(c: disk::Config) -> Result<Self, Self::Error> {
        if !(1..=512).contains(&c.habitat_side) {
            return Err("invalid habitat side");
        }
        Ok(Self {
            habitat_side: c.habitat_side,
            initial_plants: c.initial_plants,
            initial_animals: c.initial_animals,
            plants_per_chunk: c.plants_per_chunk,
            animals_per_chunk: c.animals_per_chunk,
            plant_interval: c
                .plant_interval
                .try_into()
                .map_err(|_| "zero plant interval")?,
            growth_ticks: c
                .growth_ticks
                .try_into()
                .map_err(|_| "zero growth interval")?,
            mature_biomass: c
                .mature_biomass
                .try_into()
                .map_err(|_| "zero mature biomass")?,
            lifespan: c.lifespan.try_into().map_err(|_| "zero plant lifespan")?,
        })
    }
}
