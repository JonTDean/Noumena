//! The SDK host traits for [`NativeHost`]: each request checked and charged in the order the
//! matching guest import uses, then answered by the trusted host.
use super::NativeHost;
use crate::runtime::{InvocationHost, bindings::wit::definition_wire_bytes};
use noumena_mod_sdk::{
    Batch, Context, Coord, FaultCode, Host, HostError, HostResult, MigrationHost, PathOutcome,
    PathRequest, PlanHost, Query, Receipt, SpatialQuery, WorldInfo,
    abi::Command,
    guest::{Event, EventQuery, checks},
    schema::{Definition, DefinitionKey},
};

impl<H: InvocationHost> PlanHost for NativeHost<'_, H> {
    fn context(&self) -> HostResult<Context> {
        self.read(|| self.charge(16), |h| h.context(), |_| 0)
    }

    fn world(&self) -> HostResult<WorldInfo> {
        self.read(|| self.charge(80), |h| h.world(), |_| 0)
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        let names = (keys.iter()).filter_map(|key| match key {
            DefinitionKey::Name(name) => Some(name.len()),
            DefinitionKey::Id(_) => None,
        });
        self.read(
            || {
                checks::definition_count(keys.len())?;
                self.charge(keys.len() * 12)?;
                names.into_iter().try_for_each(|len| self.charge(len))
            },
            |h| h.definitions(keys),
            |defs| defs.iter().map(definition_wire_bytes).sum(),
        )
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        self.read(
            || {
                self.charge(72)?;
                query.validate()
            },
            |h| h.query(query),
            |batch| batch.bytes.len() + 16,
        )
    }
}

impl<H: InvocationHost> Host for NativeHost<'_, H> {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>> {
        self.read(
            || {
                self.charge(24)?;
                checks::event_query(&query)
            },
            |h| h.events(query),
            |events| events.iter().map(|e| e.payload.len() + 16).sum(),
        )
    }

    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        self.read(
            || {
                checks::terrain_count(positions.len())?;
                self.charge(positions.len() * 12)
            },
            |h| h.terrain(positions),
            |tiles| tiles.len() * 4,
        )
    }

    fn spatial(&self, queries: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        self.read(
            || {
                checks::spatial_count(queries.len())?;
                self.charge(queries.len() * 72)?;
                checks::spatial(queries)
            },
            |h| {
                let batches = h.spatial(queries)?;
                checks::spatial_results(&batches)?;
                Ok(batches)
            },
            |batches| batches.iter().map(|b| b.bytes.len() + 16).sum(),
        )
    }

    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        self.read(
            || {
                checks::path_count(requests.len())?;
                self.charge(requests.len() * 56)?;
                checks::paths(requests)
            },
            |h| h.paths(requests),
            |outcomes| (outcomes.iter()).map(path_wire_bytes).sum(),
        )
    }

    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        self.read(|| self.charge(24), |h| h.random(stream, counter), |_| 0)
    }

    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        let receipt = self.write(commands, || Ok(()), |h| h.submit(commands))?;
        self.charge(receipt.spawned.len() * 8)?;
        Ok(receipt)
    }
}

impl<H: InvocationHost> MigrationHost for NativeHost<'_, H> {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()> {
        let owned = |c: &Command<'_>| matches!(c, Command::Put { .. } | Command::Remove { .. });
        let check = || match commands.iter().all(owned) {
            true => Ok(()),
            false => Err(HostError::new(
                FaultCode::ReadOnly,
                "migration allows only put and remove commands",
            )),
        };
        self.write(commands, check, |h| {
            InvocationHost::submit_migration(h, commands)
        })
    }
}

fn path_wire_bytes(outcome: &PathOutcome) -> usize {
    match outcome {
        PathOutcome::Found(steps) => 8 + steps.len() * 12,
        PathOutcome::Unreachable | PathOutcome::Budget => 4,
    }
}
