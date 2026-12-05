use super::*;
use crate::ecology::{Animal, AnimalActivity, BaseSpecies, Plant};
use noumena_mod_host::package::Registry;
use noumena_mod_sdk::{SpeciesId, schema::SchemaKind};
use noumena_save::{ecology::v3, mods::GrassSettings};
mod snapshot;
pub use snapshot::snapshot_session;

/// Decode the native-backed records once. The allocator also covers generic-only entities and
/// IDs already retired. Disabled/replaced systems can leave records overdue at the saved tick.
pub fn restore_session(
    data: v3::EcologyData,
    last_id: u64,
    grass: Option<GrassSettings>,
    registry: &Registry,
    generator: &WorldGen,
    tick: u64,
) -> Result<(EcologyState, EcologyConfig, RequestedView), String> {
    let base = BaseSpecies::resolve(|name| registry.id(name))?;
    let c = data.config;
    let mut config = disk::Config {
        habitat_side: c.habitat_side,
        initial_plants: c.initial_plants,
        initial_animals: c.initial_animals,
        plants_per_chunk: c.plants_per_chunk,
        animals_per_chunk: c.animals_per_chunk,
        ..Default::default()
    };
    let profile = registry
        .species(base.grass)
        .ok_or("missing base grass profile")?;
    let profile = noumena_base_rules::profile::GrassProfile::read(&profile.profile)
        .map_err(|e| e.to_string())?;
    let grass = grass.unwrap_or(GrassSettings {
        plant_interval: profile.plant_interval.get(),
        growth_ticks: profile.growth_ticks.get(),
        mature_biomass: profile.mature_biomass.get(),
        lifespan: profile.lifespan.get(),
    });
    config.plant_interval = grass.plant_interval;
    config.growth_ticks = grass.growth_ticks;
    config.mature_biomass = grass.mature_biomass;
    config.lifespan = grass.lifespan;
    let header = disk::EcologyData {
        config,
        habitat: data.habitat,
        view: data.view,
        animals_seeded: data.animals_seeded,
        ..Default::default()
    };
    let (mut state, config, view) = restore(header, generator, tick)?;
    state.base = base;
    state.reserve_through(last_id);
    let valid = |id, species, kind, last, next: u64| -> Result<SpeciesId, String> {
        let species = SpeciesId(species);
        let def = registry
            .species(species)
            .ok_or_else(|| format!("unknown species {} on entity {id}", species.0))?;
        if def.schema.kind != kind || last > tick || next < u64::saturating_add(last, 1) {
            return Err(format!(
                "incompatible saved record schema or deadline on entity {id}"
            ));
        }
        Ok(species)
    };
    let mut previous = 0;
    for p in data.plants {
        let pos = super::records::position(&state, p.id, p.position, &generator.config)?;
        let species = valid(
            p.id,
            p.species,
            SchemaKind::Plant,
            p.last_accounted,
            p.next_update,
        )?;
        if p.id <= previous || state.plant_on(pos).is_some() {
            return Err("unordered plant IDs or occupied plant tile".into());
        }
        previous = p.id;
        state.place_plant(
            p.id,
            Plant {
                species,
                position: pos,
                biomass: p.biomass,
                age_ticks: p.age_ticks,
                growth_remainder: p.growth_remainder,
                last_accounted: p.last_accounted,
                next_update: p.next_update,
            },
        );
    }
    previous = 0;
    for a in data.animals {
        let pos = super::records::position(&state, a.id, a.position, &generator.config)?;
        let species = valid(
            a.id,
            a.species,
            SchemaKind::Animal,
            a.last_accounted,
            a.next_update,
        )?;
        if a.id <= previous {
            return Err("unordered animal IDs".into());
        }
        previous = a.id;
        let activity = match a.activity {
            disk::Activity::Resting => AnimalActivity::Resting,
            disk::Activity::Wandering => AnimalActivity::Wandering,
            disk::Activity::Seeking(id) if id > 0 && id <= last_id => AnimalActivity::Seeking(id),
            disk::Activity::Seeking(_) => return Err("unissued food target".into()),
        };
        state.place_animal(
            a.id,
            Animal {
                species,
                position: pos,
                hunger: a.hunger,
                fatigue: a.fatigue,
                age_ticks: a.age_ticks,
                reproduce_after: a.reproduce_after,
                activity,
                last_accounted: a.last_accounted,
                next_update: a.next_update,
            },
        );
    }
    for animal in state.animals().values() {
        if let AnimalActivity::Seeking(id) = animal.activity
            && state.animals().contains_key(&id)
        {
            return Err("food target refers to an animal".into());
        }
    }
    Ok((state, config, view))
}
