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
    pub(crate) fn from_registry(
        registry: &noumena_mod_host::package::Registry,
    ) -> Result<Self, String> {
        use noumena_mod_sdk::schema::SchemaKind;
        let base = Self::resolve(|name| registry.id(name))?;
        for (name, id, expected) in [
            (MEADOW_GRASS, base.grass, SchemaKind::Plant),
            (MEADOW_GRAZER, base.grazer, SchemaKind::Animal),
        ] {
            let actual = registry
                .species(id)
                .map(|definition| definition.schema.kind);
            if actual != Some(expected) {
                return Err(format!(
                    "{name} requires the {expected:?} schema, found {actual:?}"
                ));
            }
        }
        Ok(base)
    }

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
        static BASE: std::sync::OnceLock<BaseSpecies> = std::sync::OnceLock::new();
        *BASE.get_or_init(|| {
            let set = crate::base_packages(&[]).expect("embedded base package");
            Self::from_registry(set.registry()).expect("embedded base species")
        })
    }
}

impl super::EcologyState {
    /// Binds this ecology to `base`, the base species' IDs in the registry mods run with, and
    /// renumbers every record of the old base species to match. Refused, changing nothing, if a
    /// record holds any other species.
    pub fn rebind(&mut self, base: BaseSpecies) -> Result<(), String> {
        let old = self.base;
        let map = |species| match species {
            s if s == old.grass => Some(base.grass),
            s if s == old.grazer => Some(base.grazer),
            _ => None,
        };
        let plants = self.plants.values().map(|plant| plant.species);
        let mut species = plants.chain(self.herd.records.values().map(|animal| animal.species));
        if let Some(other) = species.find(|&s| map(s).is_none()) {
            return Err(format!(
                "species {} in the ecology is not a base species",
                other.0
            ));
        }
        for plant in self.plants.values_mut() {
            plant.species = map(plant.species).expect("checked above");
        }
        for animal in self.herd.records.values_mut() {
            animal.species = map(animal.species).expect("checked above");
        }
        self.base = base;
        Ok(())
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecology::{EcologyState, Plant};
    use bevy_math::IVec3;

    #[test]
    fn rebinding_refuses_a_species_outside_the_base_and_changes_nothing() {
        let plant = |species, x| Plant {
            species,
            position: IVec3::new(x, 0, 0),
            biomass: 1,
            age_ticks: 0,
            growth_remainder: 0,
            last_accounted: 0,
            next_update: 1,
        };
        let mut state = EcologyState::default();
        state.insert_plant(1, plant(BaseSpecies::default().grass, 0));
        state.insert_plant(2, plant(SpeciesId(300), 1));
        let moved = BaseSpecies {
            grass: SpeciesId(13),
            grazer: SpeciesId(15),
        };
        let error = state.rebind(moved).unwrap_err();
        assert!(error.contains("300"), "{error}");
        assert_eq!(state.base(), BaseSpecies::default());
        assert_eq!(state.plants()[&1].species, BaseSpecies::default().grass);
    }
}
