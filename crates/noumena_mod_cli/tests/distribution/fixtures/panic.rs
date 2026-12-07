//! Compiled only as a guest inside the disposable public SDK project.
#![forbid(unsafe_code)]
use noumena_mod_sdk::{Chunk, Host, HostResult, MigrationHost, PlanHost, Rule};

struct FaultFixture;

impl Rule for FaultFixture {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(vec![0])
    }

    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }

    fn run(&self, _: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        if system == "guard.rust:panic" {
            panic!("intentional Rust guest panic");
        }
        Ok(vec![state[0].wrapping_add(1)])
    }

    fn migrate(
        &self,
        _: &mut dyn MigrationHost,
        _: u32,
        _: u32,
        state: &[u8],
    ) -> HostResult<Vec<u8>> {
        Ok(state.to_vec())
    }
}

noumena_mod_sdk::export_rule!(FaultFixture);
