use super::{super::*, animals::seed_profiled_animals};
use noumena_base_rules::profile::{GrassProfile, GrazerProfile};
use noumena_mod_host::package::PackageSet;
use noumena_mod_sdk::SpeciesId;
use std::sync::LazyLock;

pub(in crate::ecology) fn default_grazer() -> GrazerProfile {
    static GRAZER: LazyLock<GrazerProfile> = LazyLock::new(|| {
        let set = crate::base_packages(&[]).expect("shipped base package");
        let id = set.registry().id(MEADOW_GRAZER).expect("shipped grazer");
        GrazerProfile::read(
            &set.registry()
                .species(SpeciesId(id))
                .expect("shipped species")
                .profile,
        )
        .expect("shipped grazer profile")
    });
    *GRAZER
}

pub(in crate::ecology) fn grass(cfg: &EcologyConfig) -> GrassProfile {
    GrassProfile {
        plant_interval: cfg.plant_interval,
        growth_ticks: cfg.growth_ticks,
        mature_biomass: cfg.mature_biomass,
        lifespan: cfg.lifespan,
        offspring_biomass: 1,
    }
}

/// Seed configured counts at eligible habitat sites using the candidate's effective, public profiles.
pub fn seed_session(
    set: &PackageSet,
    generator: &WorldGen,
    store: &mut ChunkStore,
    registry: &MaterialRegistry,
) -> Result<(EcologyConfig, EcologyState), String> {
    let reg = set.registry();
    let species = |name| {
        reg.id(name)
            .and_then(|id| reg.species(SpeciesId(id)))
            .ok_or_else(|| format!("missing base species {name}"))
    };
    let plant = GrassProfile::read(&species(MEADOW_GRASS)?.profile).map_err(|e| e.to_string())?;
    let grazer =
        GrazerProfile::read(&species(MEADOW_GRAZER)?.profile).map_err(|e| e.to_string())?;
    let c = reg
        .ecology("noumena.base:ecology")
        .ok_or("missing base ecology config")?;
    let cfg = EcologyConfig {
        habitat_side: c.habitat_side,
        initial_plants: c.initial_plants,
        initial_animals: c.initial_animals,
        plants_per_chunk: c.plants_per_chunk,
        animals_per_chunk: c.animals_per_chunk,
        plant_interval: plant.plant_interval,
        growth_ticks: plant.growth_ticks,
        mature_biomass: plant.mature_biomass,
        lifespan: plant.lifespan,
    };
    let mut state = EcologyState::with_base(BaseSpecies::resolve(|name| reg.id(name))?);
    seed_profiled_plants(generator, store, registry, &cfg, &mut state, 0, &plant)?;
    seed_profiled_animals(generator, store, registry, &cfg, &mut state, 0, &grazer)?;
    Ok((cfg, state))
}

pub(in crate::ecology) fn plant_founder(
    profile: &GrassProfile,
    species: SpeciesId,
    position: bevy_math::IVec3,
    seed: u64,
    t: u64,
) -> Plant {
    use super::rank;
    let p = noumena_mod_sdk::Coord {
        x: position.x,
        y: position.y,
        z: position.z,
    };
    let founder = profile.founder(species, p, seed, rank(b"founder-age", seed, position), t);
    Plant {
        species: founder.species,
        position,
        age_ticks: founder.age_ticks,
        biomass: founder.biomass,
        growth_remainder: founder.growth_remainder,
        last_accounted: t,
        next_update: founder.next_update,
    }
}
