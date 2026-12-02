//! The SDK host traits for [`NativeHost`]: each request checked outside the host, then answered
//! by the trusted host.
use super::NativeHost;
use crate::runtime::InvocationHost;
use noumena_mod_sdk::{
    Batch, Context, Coord, Host, HostResult, MigrationHost, PathOutcome, PathRequest, PlanHost,
    Query, Receipt, SpatialQuery, WorldInfo,
    abi::Command,
    guest::{Event, EventQuery, checks},
    schema::{Definition, DefinitionKey},
};

impl<H: InvocationHost> PlanHost for NativeHost<'_, H> {
    fn context(&self) -> HostResult<Context> {
        self.read(|| Ok(()), |h| h.context())
    }

    fn world(&self) -> HostResult<WorldInfo> {
        self.read(|| Ok(()), |h| h.world())
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        self.read(
            || checks::definition_count(keys.len()),
            |h| h.definitions(keys),
        )
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        self.read(|| query.validate(), |h| h.query(query))
    }
}

impl<H: InvocationHost> Host for NativeHost<'_, H> {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>> {
        self.read(|| checks::event_query(&query), |h| h.events(query))
    }

    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        self.read(
            || checks::terrain_count(positions.len()),
            |h| h.terrain(positions),
        )
    }

    fn spatial(&self, queries: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        self.read(
            || checks::spatial(queries),
            |h| {
                let batches = h.spatial(queries)?;
                checks::spatial_results(&batches)?;
                Ok(batches)
            },
        )
    }

    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        self.read(|| checks::paths(requests), |h| h.paths(requests))
    }

    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        self.read(|| Ok(()), |h| h.random(stream, counter))
    }

    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        self.write(|h| h.submit(commands))
    }
}

impl<H: InvocationHost> MigrationHost for NativeHost<'_, H> {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()> {
        self.write(|h| InvocationHost::submit_migration(h, commands))
    }
}
