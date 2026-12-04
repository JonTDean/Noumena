//! A native rule that submits one scripted batch from `t.m:far`, the first system of each tick,
//! at a given tick, then runs its scans, and its searches from the systems they name; and
//! ecology records as payloads of the public schemas.
use super::super::reader::{Scan, coord, page};
use super::super::spatial::search::{Search, search};
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, Host, HostResult, MigrationHost, PlanHost, Rule,
    abi::Command,
    schema::{self, Activity, DefinitionKey},
};
use noumena_sim::ecology::{Animal, AnimalActivity, Plant};
use std::sync::{Arc, Mutex};

pub const PLANT: &str = "noumena.base:plant";
pub const ANIMAL: &str = "noumena.base:animal";

/// A scripted command, naming its component.
#[derive(Clone, Debug)]
pub enum Write {
    Spawn(&'static str, Vec<u8>),
    Put(u64, &'static str, Vec<u8>),
    Remove(u64, &'static str),
    Despawn(u64),
}

/// Submits `batch` at the tick `at`, keeping the IDs of the entities it spawned, then pages
/// through `reads` in the same invocation; runs each of `searches` at that tick too.
#[derive(Clone, Default)]
pub struct Writer {
    pub at: u64,
    pub batch: Arc<Mutex<Vec<Write>>>,
    pub spawned: Arc<Mutex<Vec<u64>>>,
    pub reads: Arc<Mutex<Vec<Scan>>>,
    pub searches: Arc<Mutex<Vec<Search>>>,
}

fn component(host: &dyn PlanHost, name: &str) -> HostResult<ComponentId> {
    let key = DefinitionKey::Name(name.into());
    Ok(ComponentId(
        host.definitions(&[key])?[0].as_ref().unwrap().id,
    ))
}

impl Rule for Writer {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }

    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }

    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        if host.context()?.tick != self.at {
            return Ok(state.to_vec());
        }
        if system == "t.m:far" {
            self.submit(host)?;
        }
        for planned in self.searches.lock().unwrap().iter() {
            if planned.system == system {
                search(&*host, planned)?;
            }
        }
        Ok(state.to_vec())
    }

    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, s: &[u8]) -> HostResult<Vec<u8>> {
        Ok(s.to_vec())
    }
}

impl Writer {
    /// Submits the batch, then pages through the scans.
    fn submit(&self, host: &mut dyn Host) -> HostResult<()> {
        let batch = self.batch.lock().unwrap().clone();
        let mut commands = Vec::new();
        for write in &batch {
            commands.push(match write {
                Write::Spawn(name, payload) => {
                    let component = component(&*host, name)?;
                    Command::Spawn { component, payload }
                }
                Write::Put(raw, name, payload) => {
                    let (entity, component) = (EntityId::new(*raw)?, component(&*host, name)?);
                    Command::Put {
                        entity,
                        component,
                        payload,
                    }
                }
                Write::Remove(raw, name) => {
                    let (entity, component) = (EntityId::new(*raw)?, component(&*host, name)?);
                    Command::Remove { entity, component }
                }
                Write::Despawn(raw) => Command::Despawn {
                    entity: EntityId::new(*raw)?,
                },
            });
        }
        let receipt = host.submit(&commands)?;
        let spawned = receipt.spawned.iter().map(|entity| entity.get());
        self.spawned.lock().unwrap().extend(spawned);
        for scan in self.reads.lock().unwrap().iter() {
            page(&*host, scan, scan.bounds)?;
        }
        Ok(())
    }
}

pub fn plant_payload(p: &Plant) -> Vec<u8> {
    let (species, position, biomass, age_ticks) =
        (p.species, coord(p.position), p.biomass, p.age_ticks);
    let (growth_remainder, last_accounted, next_update) =
        (p.growth_remainder, p.last_accounted, p.next_update);
    let plant = schema::Plant {
        species,
        position,
        biomass,
        age_ticks,
        growth_remainder,
        last_accounted,
        next_update,
    };
    plant.encode().to_vec()
}

pub fn animal_payload(a: &Animal) -> Vec<u8> {
    let activity = match a.activity {
        AnimalActivity::Wandering => Activity::Wandering,
        AnimalActivity::Seeking(target) => Activity::Seeking(EntityId::new(target).unwrap()),
        AnimalActivity::Resting => Activity::Resting,
    };
    let (species, position, hunger, fatigue) = (a.species, coord(a.position), a.hunger, a.fatigue);
    let (age_ticks, reproduce_after) = (a.age_ticks, a.reproduce_after);
    let (last_accounted, next_update) = (a.last_accounted, a.next_update);
    let animal = schema::Animal {
        species,
        position,
        hunger,
        fatigue,
        age_ticks,
        reproduce_after,
        activity,
        last_accounted,
        next_update,
    };
    animal.encode().expect("a valid animal").to_vec()
}
