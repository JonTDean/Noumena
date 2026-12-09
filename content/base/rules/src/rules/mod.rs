mod core;
pub mod realm;
mod records;
pub mod settlement;
use crate::profile::Catalog;
use noumena_mod_sdk::{
    Chunk, FaultCode, Host, HostError, HostResult, MigrationHost, PlanHost, Rule,
};

/// Base ecology over the public host. The package state caches registry-derived rule profiles.
pub struct BaseRules;

impl Rule for BaseRules {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        Catalog::discover(host)?.state()
    }
    fn migrate(
        &self,
        host: &mut dyn MigrationHost,
        _: u32,
        _: u32,
        _: &[u8],
    ) -> HostResult<Vec<u8>> {
        Catalog::discover(host)?.state()
    }
    fn plan(&self, host: &dyn PlanHost, system: &str, state: &[u8]) -> HostResult<Vec<Chunk>> {
        let catalog = Catalog::read(state)?;
        match system {
            "noumena.base:plants" => core::plan_plants(host, &catalog),
            "noumena.base:animals" => core::plan_animals(host, &catalog),
            "noumena.base:pawns" | "noumena.base:jobs" => crate::pawns::plan_pawns(host),
            "noumena.base:settlement" => settlement::plan_settlement(host),
            "noumena.base:events" => core::events::plan_events(host),
            "noumena.base:worlds" => realm::worlds::plan_worlds(host),
            "noumena.base:factions" => realm::factions::plan_factions(host),
            _ => Err(HostError::new(FaultCode::InvalidId, system)),
        }
    }
    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        let catalog = Catalog::read(state)?;
        match system {
            "noumena.base:plants" => core::run_plants(host, &catalog)?,
            "noumena.base:animals" => core::run_animals(host, &catalog)?,
            "noumena.base:pawns" => crate::pawns::run_pawns(host)?,
            "noumena.base:jobs" => crate::pawns::run_jobs(host)?,
            "noumena.base:settlement" => settlement::run_settlement(host)?,
            "noumena.base:events" => core::events::run_events(host)?,
            "noumena.base:worlds" => realm::worlds::run_worlds(host)?,
            "noumena.base:factions" => realm::factions::run_factions(host)?,
            _ => return Err(HostError::new(FaultCode::InvalidId, system)),
        }
        Ok(state.to_vec())
    }
}
