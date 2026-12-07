//! A native rule whose systems plan one terrain footprint, with any chunks it gives one system
//! after it, or none if it leaves them out, and, at each tick its script names for them, write
//! terrain and search paths in turn, keeping each call's outcomes; and that searches paths as
//! its package initializes, keeping any fault.
use noumena_mod_sdk::{
    Chunk, Coord, FaultCode, Host, HostResult, MigrationHost, PathOutcome, PathRequest, PlanHost,
    Rule, abi::Command,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub enum Step {
    Write(Vec<(Coord, u32)>),
    Paths(Vec<PathRequest>),
    Neighbors(Vec<(noumena_mod_sdk::NeighborRequest, noumena_mod_sdk::EdgeMask)>),
}

/// The steps of each system at each tick, by tick and system.
pub type Script = BTreeMap<(u64, &'static str), Vec<Step>>;

/// Each path call's outcomes, with the tick and system that made it.
pub type Found = Arc<Mutex<Vec<(u64, String, Vec<PathOutcome>)>>>;

#[derive(Clone, Default)]
pub struct Walker {
    pub footprint: Vec<Chunk>,
    /// Systems that declare no footprint.
    pub undeclared: Vec<&'static str>,
    /// Chunks a system declares after the footprint's, each past the one before it, as a plan's
    /// chunks must be.
    pub declares: BTreeMap<&'static str, Vec<Chunk>>,
    pub script: Arc<Mutex<Script>>,
    pub found: Found,
    pub initialize: Vec<PathRequest>,
    pub initialized: Arc<Mutex<Option<FaultCode>>>,
}

impl Rule for Walker {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        if !self.initialize.is_empty() {
            let refused = host.paths(&self.initialize).err().map(|error| error.code);
            *self.initialized.lock().unwrap() = refused;
        }
        Ok(Vec::new())
    }

    fn plan(&self, _: &dyn PlanHost, system: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        if self.undeclared.contains(&system) {
            return Ok(Vec::new());
        }
        let more = self.declares.get(system).into_iter().flatten();
        Ok(self.footprint.iter().chain(more).cloned().collect())
    }

    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        let tick = host.context()?.tick;
        let script = self.script.lock().unwrap();
        let steps = script
            .iter()
            .find(|((at, name), _)| *at == tick && *name == system);
        for step in steps.map(|(_, steps)| steps.clone()).unwrap_or_default() {
            match step {
                Step::Write(writes) => {
                    let edit =
                        |&(position, tile): &(Coord, u32)| Command::Terrain { position, tile };
                    host.submit(&writes.iter().map(edit).collect::<Vec<_>>())?;
                }
                Step::Neighbors(cases) => {
                    let (requests, expected): (Vec<_>, Vec<_>) = cases.into_iter().unzip();
                    assert_eq!(host.neighbors(&requests)?, expected);
                }
                Step::Paths(requests) => {
                    let outcomes = host.paths(&requests)?;
                    let found = (tick, system.to_owned(), outcomes);
                    self.found.lock().unwrap().push(found);
                }
            }
        }
        Ok(state.to_vec())
    }

    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, s: &[u8]) -> HostResult<Vec<u8>> {
        Ok(s.to_vec())
    }
}
