//! A native rule that reads the ecology's records through queries, page by page, as it plans and
//! as it runs; the scans it runs; and how a record should read through the public schemas.
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, EntityId, Host, HostResult, MigrationHost, PlanHost, Query,
    Rule, WorldInfo,
    abi::Records,
    schema::{self, Activity, DefinitionKey},
};
use noumena_sim::ecology::{Animal, AnimalActivity, Plant};
use std::sync::{Arc, Mutex};

/// Each record a scan found, as its entity ID and payload.
pub type Found = Arc<Mutex<Vec<(u64, Vec<u8>)>>>;

/// One query, paged: its component, its filters (`habitat` takes its bounds from the world's
/// habitat), its page size (7 unless given), what it found, and each page's length.
#[derive(Clone, Default)]
pub struct Scan {
    pub component: &'static str,
    pub due: Option<u64>,
    pub bounds: Option<Bounds>,
    pub habitat: bool,
    pub limit: Option<u32>,
    pub found: Found,
    pub pages: Arc<Mutex<Vec<usize>>>,
}

impl Scan {
    pub fn new(component: &'static str) -> Self {
        Self {
            component,
            ..Self::default()
        }
    }

    pub fn ids(&self) -> Vec<u64> {
        let found = self.found.lock().unwrap();
        found.iter().map(|(id, _)| *id).collect()
    }

    /// Whether every page after the first held a record: a full last page says none follow.
    pub fn paged_tightly(&self) -> bool {
        self.pages
            .lock()
            .unwrap()
            .iter()
            .skip(1)
            .all(|&len| len > 0)
    }
}

/// Runs every scan from `t.m:far`, the first system of each tick, at the tick [`READ_AT`], and
/// `planned` as it plans that tick; and keeps the world as it read it.
#[derive(Clone, Default)]
pub struct Reader {
    pub scans: Arc<Mutex<Vec<Scan>>>,
    pub planned: Option<Scan>,
    pub world: Arc<Mutex<Option<WorldInfo>>>,
}

/// Late enough that animals have grown hungry and set out for food.
pub const READ_AT: u64 = 200;

/// Pages through `scan`'s records within `bounds`.
pub fn page(host: &dyn PlanHost, scan: &Scan, bounds: Option<Bounds>) -> HostResult<()> {
    let key = DefinitionKey::Name(scan.component.into());
    let component = ComponentId(host.definitions(&[key])?[0].as_ref().unwrap().id);
    let (mut after, due, limit) = (EntityId::START, scan.due, scan.limit.unwrap_or(7));
    loop {
        let query = Query {
            component,
            after,
            limit,
            due,
            bounds,
        };
        let batch = host.query(query)?;
        let records = Records::decode(&batch.bytes)?;
        scan.pages.lock().unwrap().push(records.iter().len());
        let found = records.iter().map(|r| (r.entity.get(), r.payload.to_vec()));
        scan.found.lock().unwrap().extend(found);
        match batch.next {
            Some(next) => after = next,
            None => return Ok(()),
        }
    }
}

impl Rule for Reader {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }

    fn plan(&self, host: &dyn PlanHost, system: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        if let Some(scan) = &self.planned
            && system == "t.m:far"
            && host.context()?.tick == READ_AT
        {
            page(host, scan, None)?;
        }
        Ok(Vec::new())
    }

    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        if system != "t.m:far" || host.context()?.tick != READ_AT {
            return Ok(state.to_vec());
        }
        let world = host.world()?;
        *self.world.lock().unwrap() = Some(world);
        for scan in self.scans.lock().unwrap().iter() {
            let bounds = if scan.habitat {
                world.habitat
            } else {
                scan.bounds
            };
            page(&*host, scan, bounds)?;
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
