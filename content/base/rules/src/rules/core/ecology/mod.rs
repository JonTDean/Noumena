//! Base plant and animal ecology rules.

mod animals;
mod plants;

use super::{Catalog, records};
use noumena_mod_sdk::{Chunk, Host, HostResult, PlanHost};

pub(super) fn plan_plants(host: &dyn PlanHost, catalog: &Catalog) -> HostResult<Vec<Chunk>> {
    plants::plan(host, catalog)
}

pub(super) fn run_plants(host: &mut dyn Host, catalog: &Catalog) -> HostResult<()> {
    plants::run(host, catalog)
}

pub(super) fn plan_animals(host: &dyn PlanHost, catalog: &Catalog) -> HostResult<Vec<Chunk>> {
    animals::plan(host, catalog)
}

pub(super) fn run_animals(host: &mut dyn Host, catalog: &Catalog) -> HostResult<()> {
    animals::run(host, catalog)
}
