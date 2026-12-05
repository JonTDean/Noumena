//! The SDK host traits for [`NativeHost`]: each request checked and charged in the order the
//! matching guest import uses, then answered by the trusted host.
use super::NativeHost;
use crate::runtime::{InvocationHost, bindings::wit::sizes};
use noumena_mod_sdk::{
    Batch, Context, Coord, FaultCode, Host, HostError, HostResult, MigrationHost, PathOutcome,
    PathRequest, PlanHost, Query, Receipt, SpatialQuery, WorldInfo,
    abi::Command,
    guest::{Event, EventQuery, checks},
    schema::{Definition, DefinitionKey},
};

impl<H: InvocationHost> PlanHost for NativeHost<'_, H> {
    fn context(&self) -> HostResult<Context> {
        self.read(|| self.charge(sizes::CONTEXT), |h| h.context(), |_| 0)
    }

    fn world(&self) -> HostResult<WorldInfo> {
        self.read(|| self.charge(sizes::WORLD_INFO), |h| h.world(), |_| 0)
    }

    fn world_metadata(&self) -> HostResult<noumena_mod_sdk::WorldMetadata> {
        self.read(
            || self.charge(sizes::WORLD_METADATA),
            |host| host.world_metadata(),
            |_| 0,
        )
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        let names = (keys.iter()).filter_map(|key| match key {
            DefinitionKey::Name(name) => Some(name.len()),
            DefinitionKey::Id(_) => None,
        });
        self.read(
            || {
                checks::definition_count(keys.len())?;
                self.charge(keys.len() * sizes::DEFINITION_KEY)?;
                names.into_iter().try_for_each(|len| self.charge(len))
            },
            |h| h.definitions(keys),
            |defs| defs.iter().map(sizes::definition).sum(),
        )
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        self.read(
            || {
                self.charge(sizes::QUERY)?;
                query.validate()
            },
            |h| h.query(query),
            sizes::batch,
        )
    }
}

impl<H: InvocationHost> Host for NativeHost<'_, H> {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>> {
        self.read(
            || {
                self.charge(sizes::EVENT_QUERY)?;
                checks::event_query(&query)
            },
            |h| h.events(query),
            |events| events.iter().map(sizes::event).sum(),
        )
    }

    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        self.read(
            || {
                checks::terrain_count(positions.len())?;
                self.charge(positions.len() * sizes::COORD)
            },
            |h| h.terrain(positions),
            |tiles| tiles.len() * sizes::TILE,
        )
    }

    fn spatial(&self, queries: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        self.read(
            || {
                checks::spatial_count(queries.len())?;
                self.charge(queries.len() * sizes::SPATIAL_QUERY)?;
                checks::spatial(queries)
            },
            |h| {
                let batches = h.spatial(queries)?;
                checks::spatial_results(&batches)?;
                Ok(batches)
            },
            |batches| batches.iter().map(sizes::batch).sum(),
        )
    }

    fn neighbors(
        &self,
        requests: &[noumena_mod_sdk::NeighborRequest],
    ) -> HostResult<Vec<noumena_mod_sdk::EdgeMask>> {
        self.read(
            || {
                checks::neighbor_count(requests.len())?;
                self.charge(requests.len() * sizes::NEIGHBOR_REQUEST)
            },
            |h| h.neighbors(requests),
            |masks| masks.len() * sizes::EDGE_MASK,
        )
    }

    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        self.read(
            || {
                checks::path_count(requests.len())?;
                self.charge(requests.len() * sizes::PATH_REQUEST)?;
                checks::paths(requests)
            },
            |h| h.paths(requests),
            |outcomes| outcomes.iter().map(sizes::path).sum(),
        )
    }

    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        let charge = || self.charge(sizes::RANDOM);
        self.read(charge, |h| h.random(stream, counter), |_| 0)
    }

    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        let receipt = self.write(commands, || Ok(()), |h| h.submit(commands))?;
        self.charge(receipt.spawned.len() * sizes::SPAWNED_ID)?;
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
