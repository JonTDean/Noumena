//! A native rule whose `t.m:far` declares a terrain footprint as it plans, and at the tick `at`
//! reads tiles, writes others in one batch and reads the first again, keeping what it read; it
//! reads them as its package initializes too, and writes them if `initialize_writes`, keeping
//! each fault.
use noumena_mod_sdk::{
    Chunk, Coord, FaultCode, Host, HostResult, MigrationHost, PlanHost, Rule, abi::Command,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct Former {
    pub at: u64,
    pub footprint: Vec<Chunk>,
    pub reads: Vec<Coord>,
    pub writes: Arc<Mutex<Vec<(Coord, u32)>>>,
    pub seen: Arc<Mutex<Vec<Vec<u32>>>>,
    pub initialized: Arc<Mutex<Vec<Option<FaultCode>>>>,
    pub initialize_writes: bool,
}

/// Each of `writes` as a command.
fn edits(writes: &[(Coord, u32)]) -> Vec<Command<'static>> {
    let edit = |&(position, tile): &(Coord, u32)| Command::Terrain { position, tile };
    writes.iter().map(edit).collect()
}

impl Rule for Former {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        let read = host.terrain(&self.reads).err().map(|error| error.code);
        self.initialized.lock().unwrap().push(read);
        if self.initialize_writes {
            let writes = self.writes.lock().unwrap().clone();
            let write = host.submit(&edits(&writes)).err().map(|error| error.code);
            self.initialized.lock().unwrap().push(write);
        }
        Ok(Vec::new())
    }

    fn plan(&self, _: &dyn PlanHost, system: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        let far = system == "t.m:far";
        Ok(if far {
            self.footprint.clone()
        } else {
            Vec::new()
        })
    }

    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        if system != "t.m:far" || host.context()?.tick != self.at {
            return Ok(state.to_vec());
        }
        let seen = host.terrain(&self.reads)?;
        self.seen.lock().unwrap().push(seen);
        let writes = self.writes.lock().unwrap().clone();
        host.submit(&edits(&writes))?;
        let seen = host.terrain(&self.reads)?;
        self.seen.lock().unwrap().push(seen);
        Ok(state.to_vec())
    }

    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, s: &[u8]) -> HostResult<Vec<u8>> {
        Ok(s.to_vec())
    }
}

/// `position` as the API's coordinates.
pub fn coord(position: bevy_math::IVec3) -> Coord {
    let [x, y, z] = position.to_array();
    Coord { x, y, z }
}

/// The chunk holding `position`, as the API names it.
pub fn chunk(position: bevy_math::IVec3) -> Chunk {
    let [x, y, z] = noumena_world::ChunkCoord::of(position).0.to_array();
    Chunk { x, y, z }
}
