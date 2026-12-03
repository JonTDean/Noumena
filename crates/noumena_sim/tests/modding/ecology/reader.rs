//! A native rule that reads the ecology's records through queries, page by page, and the scans
//! it runs; and how a record should read through the public schemas.
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, EntityId, Host, HostResult, MigrationHost, PlanHost, Query,
    Rule,
    abi::Records,
    schema::{self, Activity, DefinitionKey},
};
use noumena_sim::ecology::{Animal, AnimalActivity, Plant};
use std::sync::{Arc, Mutex};

/// Each record a scan found, as its entity ID and payload.
pub type Found = Arc<Mutex<Vec<(u64, Vec<u8>)>>>;

/// One query, paged with a small limit: its component, its filters, and what it found.
#[derive(Clone, Default)]
pub struct Scan {
    pub component: &'static str,
    pub due: Option<u64>,
    pub bounds: Option<Bounds>,
    pub found: Found,
}

impl Scan {
    pub fn ids(&self) -> Vec<u64> {
        self.found
            .lock()
            .unwrap()
            .iter()
            .map(|(id, _)| *id)
            .collect()
    }
}

/// Runs every scan from `t.m:far`, the first system of each tick, at the tick [`READ_AT`].
pub struct Reader(pub Arc<Mutex<Vec<Scan>>>);

/// Late enough that animals have grown hungry and set out for food.
pub const READ_AT: u64 = 200;

impl Rule for Reader {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }

    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }

    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        if system != "t.m:far" || host.context()?.tick != READ_AT {
            return Ok(state.to_vec());
        }
        for scan in self.0.lock().unwrap().iter() {
            let key = DefinitionKey::Name(scan.component.into());
            let component = ComponentId(host.definitions(&[key])?[0].as_ref().unwrap().id);
            let (mut after, due, bounds) = (EntityId::START, scan.due, scan.bounds);
            loop {
                let limit = 7;
                let batch = host.query(Query {
                    component,
                    after,
                    limit,
                    due,
                    bounds,
                })?;
                let records = Records::decode(&batch.bytes)?;
                let found = records.iter().map(|r| (r.entity.get(), r.payload.to_vec()));
                scan.found.lock().unwrap().extend(found);
                match batch.next {
                    Some(next) => after = next,
                    None => break,
                }
            }
        }
        Ok(state.to_vec())
    }

    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, s: &[u8]) -> HostResult<Vec<u8>> {
        Ok(s.to_vec())
    }
}

pub fn coord(position: bevy_math::IVec3) -> Coord {
    let [x, y, z] = position.to_array();
    Coord { x, y, z }
}

pub fn plant_matches(payload: &[u8], plant: &Plant) -> bool {
    let p = plant;
    schema::Plant::decode(payload).unwrap()
        == schema::Plant {
            species: p.species,
            position: coord(p.position),
            biomass: p.biomass,
            age_ticks: p.age_ticks,
            growth_remainder: p.growth_remainder,
            last_accounted: p.last_accounted,
            next_update: p.next_update,
        }
}

pub fn animal_matches(payload: &[u8], animal: &Animal) -> bool {
    let a = animal;
    let activity = match a.activity {
        AnimalActivity::Wandering => Activity::Wandering,
        AnimalActivity::Seeking(id) => Activity::Seeking(EntityId::new(id).unwrap()),
        AnimalActivity::Resting => Activity::Resting,
    };
    schema::Animal::decode(payload).unwrap()
        == schema::Animal {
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
}
