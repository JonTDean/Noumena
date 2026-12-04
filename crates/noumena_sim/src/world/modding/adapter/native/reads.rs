//! Ecology records served to mods as public schema records. A query for a plant- or animal-kind
//! component reads the records of every species bound to it, straight from the ecology, in ID
//! order after the cursor, filtered by deadline and bounds and paged as generic records are.
//! The open transaction's own writes show through, so a mod reads what it staged.
use crate::ecology::{AnimalActivity, EcologyState, LifeId};
use bevy_math::IVec3;
use noumena_mod_host::{package::Registry, storage::Transaction};
use noumena_mod_sdk::{
    Batch, Coord, EntityId, FaultCode, HostError, HostResult, Query,
    abi::{Record, encode_records},
    schema::{Activity, Animal, Plant, SchemaKind},
};
use std::ops::Bound::{Excluded, Unbounded};

/// A record found: its ID and payload.
type Found = (LifeId, HostResult<Vec<u8>>);

/// Answers `query` for a plant- or animal-kind component, over the ecology's records as
/// `staged` leaves them. Without an ecology there are none but those staged.
pub(in super::super) fn query(
    ecology: Option<&EcologyState>,
    staged: Option<&Transaction>,
    registry: &Registry,
    query: Query,
) -> HostResult<Batch> {
    query.validate()?;
    let unknown = || HostError::new(FaultCode::InvalidId, "unknown component");
    let (_, schema) = registry.component(query.component).ok_or_else(unknown)?;
    let bound =
        |species| (registry.species(species)).is_some_and(|s| s.component == query.component);
    let filters = |position: Coord, next_update| {
        let due = query.due.is_none_or(|due| next_update <= due);
        due && query.bounds.is_none_or(|bounds| bounds.contains(position))
    };
    let wanted =
        |species, position, next_update| bound(species) && filters(coord(position), next_update);
    let (after, limit) = (query.after.get(), query.limit as usize);
    let range = (Excluded(after), Unbounded);
    let committed: Box<dyn Iterator<Item = Found>> = match (ecology, schema.kind) {
        (None, _) => Box::new(std::iter::empty()),
        (Some(ecology), SchemaKind::Plant) => Box::new(
            (ecology.plants().range(range))
                .filter(|(_, p)| wanted(p.species, p.position, p.next_update))
                .map(|(&id, p)| (id, Ok(plant_record(p).to_vec()))),
        ),
        (Some(ecology), _) => Box::new(
            (ecology.animals().range(range))
                .filter(|(_, a)| wanted(a.species, a.position, a.next_update))
                .map(|(&id, a)| (id, animal_record(a).map(|record| record.to_vec()))),
        ),
    };
    // The host validated each staged record's species against the component; the filters
    // decide whether it shows, and it replaces any record of its ID either way.
    let staged = staged
        .into_iter()
        .flat_map(|txn| txn.staged(query.component));
    let staged = staged
        .filter(|(entity, _)| entity.get() > after)
        .map(|(entity, payload)| {
            let shown = payload.filter(|payload| {
                let (position, next_update) = place(schema.kind, payload);
                filters(position, next_update)
            });
            (entity.get(), shown.map(|payload| Ok(payload.to_vec())))
        });
    let mut found = Vec::new();
    for (id, payload) in merge(committed, staged).take(limit + 1) {
        found.push((entity(id)?, payload?));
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

/// Where a staged payload, validated against its schema, puts its record, and its deadline.
fn place(kind: SchemaKind, payload: &[u8]) -> (Coord, u64) {
    const VALID: &str = "validated against its schema";
    match kind {
        SchemaKind::Plant => {
            let plant = Plant::decode(payload).expect(VALID);
            (plant.position, plant.next_update)
        }
        _ => {
            let animal = Animal::decode(payload).expect(VALID);
            (animal.position, animal.next_update)
        }
    }
}

/// Merges records in ID order: a staged record replaces a committed one of its ID, and hides it
/// where it is `None`.
fn merge<P>(
    committed: impl Iterator<Item = (LifeId, P)>,
    staged: impl Iterator<Item = (LifeId, Option<P>)>,
) -> impl Iterator<Item = (LifeId, P)> {
    let (mut committed, mut staged) = (committed.peekable(), staged.peekable());
    std::iter::from_fn(move || {
        loop {
            let next = committed.peek().map(|(id, _)| *id);
            let Some(written) = staged.peek().map(|(id, _)| *id) else {
                return committed.next();
            };
            if next.is_some_and(|next| next < written) {
                return committed.next();
            }
            if next == Some(written) {
                committed.next();
            }
            let (id, payload) = staged.next().expect("peeked");
            if let Some(payload) = payload {
                return Some((id, payload));
            }
        }
    })
}

pub(super) fn plant_record(p: &crate::ecology::Plant) -> [u8; 40] {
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

pub(super) fn animal_record(a: &crate::ecology::Animal) -> HostResult<[u8; 61]> {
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

pub(super) fn entity(id: LifeId) -> HostResult<EntityId> {
    EntityId::new(id)
}
