#![forbid(unsafe_code)]
use noumena_mod_sdk::{Chunk, Host, HostResult, MigrationHost, PlanHost, Rule};

struct Observer;

impl Rule for Observer {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(host.context()?.tick.to_le_bytes().to_vec())
    }

    fn plan(&self, _host: &dyn PlanHost, _system: &str, _state: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }

    fn run(&self, host: &mut dyn Host, _system: &str, _state: &[u8]) -> HostResult<Vec<u8>> {
        Ok(host.context()?.tick.to_le_bytes().to_vec())
    }

    fn migrate(
        &self,
        _host: &mut dyn MigrationHost,
        _from: u32,
        _to: u32,
        state: &[u8],
    ) -> HostResult<Vec<u8>> {
        Ok(state.to_vec())
    }
}

noumena_mod_sdk::export_rule!(Observer);
