//! Mods read the ecology's records through the public plant and animal schemas: every record of
//! a species bound to the component, in ID order, paged and filtered as generic records are.
use super::{ecology_app, install};
use crate::ticks;
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, EntityId, Host, HostResult, MigrationHost, PlanHost, Query,
    Rule,
    abi::Records,
    schema::{self, Activity, DefinitionKey},
};
use noumena_sim::ecology::{Animal, AnimalActivity, EcologyState, Plant};
use std::sync::{Arc, Mutex};

/// Each record a scan found, as its entity ID and payload.
type Found = Arc<Mutex<Vec<(u64, Vec<u8>)>>>;

/// One query, paged with a small limit: its component, its filters, and what it found.
#[derive(Clone, Default)]
struct Scan {
    component: &'static str,
    due: Option<u64>,
    bounds: Option<Bounds>,
    found: Found,
}

impl Scan {
    fn ids(&self) -> Vec<u64> {
        self.found
            .lock()
            .unwrap()
            .iter()
            .map(|(id, _)| *id)
            .collect()
    }
}

/// Runs every scan from `t.m:far`, the first system of each tick, at the tick [`READ_AT`].
struct Reader(Arc<Mutex<Vec<Scan>>>);

/// Late enough that animals have grown hungry and set out for food.
const READ_AT: u64 = 200;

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

fn coord(position: bevy_math::IVec3) -> Coord {
    let [x, y, z] = position.to_array();
    Coord { x, y, z }
}

fn plant_matches(payload: &[u8], plant: &Plant) -> bool {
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

fn animal_matches(payload: &[u8], animal: &Animal) -> bool {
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

#[test]
fn mods_read_every_bound_record_in_id_order_paged_and_filtered() {
    let mut app = ecology_app();
    let scan = |component, due, bounds| Scan {
        component,
        due,
        bounds,
        ..Scan::default()
    };
    let (all, herd) = (
        scan("noumena.base:plant", None, None),
        scan("noumena.base:animal", None, None),
    );
    // A plant-kind component no species is bound to has no records.
    let fern = scan("t.m:fern", None, None);
    // A deadline some plants meet and bounds around the first plant, filled in once installed.
    let (due_scan, near) = (Scan::default(), Scan::default());
    let scans = vec![all, herd, due_scan, near, fern];
    let reader = Arc::new(Mutex::new(scans));
    install(&mut app, true, Some(Box::new(Reader(reader.clone())))).expect("installed");
    // The records as the tick that reads them begins, after installing renumbered them.
    ticks(&mut app, READ_AT - 1);
    let ecology = app.world().resource::<EcologyState>();
    let (plants, animals) = (ecology.plants().clone(), ecology.animals().clone());
    let seeking = |animal: &Animal| matches!(animal.activity, AnimalActivity::Seeking(_));
    assert!(
        animals.values().any(seeking),
        "an animal's target reaches its record"
    );
    let mut deadlines: Vec<_> = plants.values().map(|plant| plant.next_update).collect();
    deadlines.sort_unstable();
    let due = deadlines[deadlines.len() / 2];
    let first = coord(plants.values().next().unwrap().position);
    let max = Coord {
        x: first.x + 8,
        y: first.y + 8,
        z: first.z + 1,
    };
    let bounds = Bounds { min: first, max };
    {
        let mut scans = reader.lock().unwrap();
        scans[2] = scan("noumena.base:plant", Some(due), None);
        scans[3] = scan("noumena.base:plant", None, Some(bounds));
    }
    ticks(&mut app, 1);
    let scans = reader.lock().unwrap().clone();
    let [all, herd, due_scan, near, fern] = &scans[..] else {
        unreachable!()
    };
    assert!(
        all.ids().iter().eq(plants.keys()),
        "every plant, in ID order, across pages"
    );
    let found = all.found.lock().unwrap();
    assert!(
        found
            .iter()
            .all(|(id, payload)| plant_matches(payload, &plants[id]))
    );
    assert!(herd.ids().iter().eq(animals.keys()));
    let found = herd.found.lock().unwrap();
    assert!(
        found
            .iter()
            .all(|(id, payload)| animal_matches(payload, &animals[id]))
    );
    let met = plants.iter().filter(|(_, plant)| plant.next_update <= due);
    let met: Vec<_> = met.map(|(id, _)| *id).collect();
    assert!(
        !met.is_empty() && met.len() < plants.len(),
        "the deadline splits them"
    );
    assert_eq!(due_scan.ids(), met);
    let inside = plants
        .iter()
        .filter(|(_, plant)| bounds.contains(coord(plant.position)));
    let inside: Vec<_> = inside.map(|(id, _)| *id).collect();
    assert!(
        !inside.is_empty() && inside.len() < plants.len(),
        "the bounds split them"
    );
    assert_eq!(near.ids(), inside);
    assert!(fern.ids().is_empty());
}
