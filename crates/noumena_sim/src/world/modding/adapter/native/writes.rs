//! Mod writes to the ecology's records. The host transaction stages them like any record; before
//! it commits they must also suit the ecology: inside its habitat, accounted no later than the
//! tick that writes them, as the ecology accounts the time since, and due only after it, since
//! that tick's preparation readied the terrain for the records due then; and one plant to a tile
//! as the transaction leaves them. Committed changes then apply to the ecology, every old record
//! withdrawn before any new one is placed, so that records may trade places in one transaction.
use super::{components, reads::coord};
use crate::ecology::{Animal, AnimalActivity, EcologyState, Plant};
use bevy_math::IVec3;
use noumena_mod_host::{
    package::Registry,
    storage::{NativeChange, ValidatedTransaction},
};
use noumena_mod_sdk::{
    Bounds, ComponentId, Coord, FaultCode, HostError, HostResult,
    schema::{self, Activity, SchemaKind},
};
use std::collections::BTreeSet;

/// A native record as the ecology holds it.
enum Record {
    Plant(Plant),
    Animal(Animal),
}

impl Record {
    /// Decodes a payload the host validated against `component`'s schema.
    fn decode(registry: &Registry, component: ComponentId, payload: &[u8]) -> Self {
        const VALID: &str = "validated against its schema";
        let (_, schema) = registry.component(component).expect("a native component");
        match schema.kind {
            SchemaKind::Plant => Self::Plant(plant(schema::Plant::decode(payload).expect(VALID))),
            _ => Self::Animal(animal(schema::Animal::decode(payload).expect(VALID))),
        }
    }
}

/// Checks the native records `validated` would leave at `tick`, in the ecology's `habitat`.
pub(in super::super) fn check(
    ecology: &EcologyState,
    registry: &Registry,
    validated: &ValidatedTransaction,
    habitat: Option<Bounds>,
    tick: u64,
    last_id: u64,
) -> HostResult<()> {
    let refuse = |message| Err(HostError::new(FaultCode::InvalidTransition, message));
    let (mut touched, mut rooted) = (BTreeSet::new(), BTreeSet::new());
    for component in components(registry) {
        for (entity, payload) in validated.staged(component) {
            touched.insert(entity.get());
            let Some(payload) = payload else { continue };
            let Some(habitat) = habitat else {
                let message = "no habitat holds plant or animal records";
                return Err(HostError::new(FaultCode::Unavailable, message));
            };
            let (position, last_accounted, next_update, is_plant) =
                match Record::decode(registry, component, payload) {
                    Record::Plant(p) => (p.position, p.last_accounted, p.next_update, true),
                    Record::Animal(a) => {
                        if let AnimalActivity::Seeking(target) = a.activity
                            && target > last_id
                        {
                            return refuse("unissued seeking target");
                        }
                        (a.position, a.last_accounted, a.next_update, false)
                    }
                };
            if !habitat.contains(coord(position)) {
                return refuse("a record outside the habitat");
            }
            if last_accounted > tick {
                return refuse("a record accounted after the tick writing it");
            }
            if next_update < tick || (next_update == tick && tick != u64::MAX) {
                return refuse("a record due by the tick writing it");
            }
            if is_plant && !rooted.insert(position.to_array()) {
                return refuse("two plants on one tile");
            }
        }
    }
    // A plant already rooted on a tile written must be written too: there, elsewhere, or away.
    for &position in &rooted {
        if let Some(other) = ecology.plant_on(IVec3::from_array(position))
            && !touched.contains(&other)
        {
            return refuse("a plant on an occupied tile");
        }
    }
    Ok(())
}

/// Applies committed `changes` to the ecology. They are accounted already, so the record log
/// entries they make are dropped.
pub(in super::super) fn apply(
    ecology: &mut EcologyState,
    registry: &Registry,
    changes: Vec<NativeChange>,
) {
    for change in &changes {
        ecology.withdraw(change.entity.get());
    }
    for NativeChange {
        component,
        entity,
        payload,
    } in changes
    {
        let Some(payload) = payload else { continue };
        match Record::decode(registry, component, &payload) {
            Record::Plant(plant) => ecology.place_plant(entity.get(), plant),
            Record::Animal(animal) => ecology.place_animal(entity.get(), animal),
        }
    }
    ecology.take_record_changes();
}

fn plant(p: schema::Plant) -> Plant {
    Plant {
        species: p.species,
        position: ivec(p.position),
        biomass: p.biomass,
        age_ticks: p.age_ticks,
        growth_remainder: p.growth_remainder,
        last_accounted: p.last_accounted,
        next_update: p.next_update,
    }
}

fn animal(a: schema::Animal) -> Animal {
    let activity = match a.activity {
        Activity::Wandering => AnimalActivity::Wandering,
        Activity::Seeking(target) => AnimalActivity::Seeking(target.get()),
        Activity::Resting => AnimalActivity::Resting,
    };
    Animal {
        species: a.species,
        position: ivec(a.position),
        hunger: a.hunger,
        fatigue: a.fatigue,
        age_ticks: a.age_ticks,
        reproduce_after: a.reproduce_after,
        activity,
        last_accounted: a.last_accounted,
        next_update: a.next_update,
    }
}

fn ivec(position: Coord) -> IVec3 {
    IVec3::new(position.x, position.y, position.z)
}
