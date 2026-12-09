//! Core base ecology (plants/animals) and event engine rules.

pub mod ecology;
pub mod events;

use super::{Catalog, records};
use noumena_mod_sdk::{Chunk, Host, HostResult, PlanHost};

pub(super) fn plan_plants(host: &dyn PlanHost, catalog: &Catalog) -> HostResult<Vec<Chunk>> {
    ecology::plan_plants(host, catalog)
}

pub(super) fn run_plants(host: &mut dyn Host, catalog: &Catalog) -> HostResult<()> {
    ecology::run_plants(host, catalog)
}

pub(super) fn plan_animals(host: &dyn PlanHost, catalog: &Catalog) -> HostResult<Vec<Chunk>> {
    ecology::plan_animals(host, catalog)
}

pub(super) fn run_animals(host: &mut dyn Host, catalog: &Catalog) -> HostResult<()> {
    ecology::run_animals(host, catalog)
}
