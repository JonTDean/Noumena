//! Ecology records served to mods as public schema records. A query for a plant- or animal-kind
//! component reads the records of every species bound to it, straight from the ecology, in ID
//! order after the cursor, filtered by deadline and bounds and paged as generic records are.
use crate::ecology::{AnimalActivity, EcologyState, LifeId};
use bevy_math::IVec3;
use noumena_mod_host::package::Registry;
use noumena_mod_sdk::{
    Batch, Coord, EntityId, FaultCode, HostError, HostResult, Query,
    abi::{Record, encode_records},
    schema::{Activity, Animal, Plant, SchemaKind},
};

/// Answers `query` for a plant- or animal-kind component. Without an ecology there are none.
pub(in super::super) fn query(
    ecology: Option<&EcologyState>,
    registry: &Registry,
    query: Query,
) -> HostResult<Batch> {
    query.validate()?;
    let unknown = || HostError::new(FaultCode::InvalidId, "unknown component");
    let (_, schema) = registry.component(query.component).ok_or_else(unknown)?;
    let bound =
        |species| (registry.species(species)).is_some_and(|s| s.component == query.component);
    let due = |next_update| query.due.is_none_or(|due| next_update <= due);
    let inside = |position| {
        query
            .bounds
            .is_none_or(|bounds| bounds.contains(coord(position)))
    };
    let wanted =
        |species, position, next_update| bound(species) && due(next_update) && inside(position);
    let (after, limit) = (query.after.get(), query.limit as usize);
    let mut found = Vec::new();
    if let Some(ecology) = ecology {
        let after = (std::ops::Bound::Excluded(after), std::ops::Bound::Unbounded);
        if schema.kind == SchemaKind::Plant {
            let plants = ecology.plants().range(after);
            let plants = plants.filter(|(_, p)| wanted(p.species, p.position, p.next_update));
            for (&id, plant) in plants.take(limit + 1) {
                found.push((entity(id)?, plant_record(plant).to_vec()));
            }
        } else {
            let animals = ecology.animals().range(after);
            let animals = animals.filter(|(_, a)| wanted(a.species, a.position, a.next_update));
            for (&id, animal) in animals.take(limit + 1) {
                found.push((entity(id)?, animal_record(animal)?.to_vec()));
            }
        }
    }
    let next = (found.len() > limit).then(|| found[limit - 1].0);
    found.truncate(limit);
    let records: Vec<_> = (found.iter())
        .map(|(entity, payload)| Record {
            entity: *entity,
            payload,
        })
        .collect();
    let bytes = encode_records(query.component, schema.version, &records)?;
    Ok(Batch { bytes, next })
}

fn plant_record(p: &crate::ecology::Plant) -> [u8; 40] {
    Plant {
        species: p.species,
        position: coord(p.position),
        biomass: p.biomass,
        age_ticks: p.age_ticks,
        growth_remainder: p.growth_remainder,
        last_accounted: p.last_accounted,
        next_update: p.next_update,
    }
    .encode()
}

fn animal_record(a: &crate::ecology::Animal) -> HostResult<[u8; 61]> {
    let activity = match a.activity {
        AnimalActivity::Wandering => Activity::Wandering,
        AnimalActivity::Seeking(target) => Activity::Seeking(entity(target)?),
        AnimalActivity::Resting => Activity::Resting,
    };
    Animal {
        species: a.species,
        position: coord(a.position),
        hunger: a.hunger,
        fatigue: a.fatigue,
        age_ticks: a.age_ticks,
        reproduce_after: a.reproduce_after,
        activity,
        last_accounted: a.last_accounted,
        next_update: a.next_update,
    }
    .encode()
}

pub(super) fn coord(position: IVec3) -> Coord {
    let [x, y, z] = position.to_array();
    Coord { x, y, z }
}

fn entity(id: LifeId) -> HostResult<EntityId> {
    EntityId::new(id)
}
