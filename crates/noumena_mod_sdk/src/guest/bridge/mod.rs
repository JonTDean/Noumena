//! The public SDK traits backed by the server world's canonical component imports.
mod defs;
mod export;
mod values;
use super::bindings::server::noumena::api::{server, types as w};
use crate::{
    abi::{Command, commands_wire_len, encode_commands},
    schema::{Definition, DefinitionKey},
    *,
};
pub use export::{publish_plan, publish_state};
use values::batch;

/// Implements only the services the host permits for the active lifecycle phase.
#[derive(Default)]
pub struct GuestHost {
    local_fault: Option<HostError>,
}

impl GuestHost {
    /// A refused local encoding has the same lifetime as a fault latched by a host import.
    pub fn finish<T>(&self, result: HostResult<T>) -> HostResult<T> {
        match &self.local_fault {
            Some(error) => Err(error.clone()),
            None => result,
        }
    }
    fn encode(&mut self, migration: bool, commands: &[Command<'_>]) -> HostResult<Vec<u8>> {
        match encode_commands(commands) {
            Ok(bytes) => Ok(bytes),
            Err(error) => {
                let bytes = u64::try_from(commands_wire_len(commands)).unwrap_or(u64::MAX);
                let rejection = match server::refuse_submit(migration, bytes, error.code as u32) {
                    Err(error) => HostError::from(error),
                    Ok(()) => HostError::new(FaultCode::Protocol, "refused submission succeeded"),
                };
                Err(self.local_fault.get_or_insert(rejection).clone())
            }
        }
    }
}

impl PlanHost for GuestHost {
    fn context(&self) -> HostResult<Context> {
        self.finish(Ok(()))?;
        let c = server::get_context()?;
        Ok(Context {
            seed: c.seed,
            tick: c.tick,
        })
    }
    fn world(&self) -> HostResult<WorldInfo> {
        self.finish(Ok(()))?;
        let v = server::get_world()?;
        Ok(WorldInfo {
            extent: v.extent.into(),
            habitat: v.habitat.map(Into::into),
            active: v.active.map(Into::into),
        })
    }
    fn world_metadata(&self) -> HostResult<WorldMetadata> {
        self.finish(Ok(()))?;
        let m = server::get_world_metadata()?;
        Ok(WorldMetadata {
            definitions: m.definitions,
            plants_per_chunk: m.plants_per_chunk,
            animals_per_chunk: m.animals_per_chunk,
            last_entity: m.last_entity,
        })
    }
    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        self.finish(Ok(()))?;
        let keys = keys
            .iter()
            .map(|k| match k {
                DefinitionKey::Name(n) => w::DefinitionKey::Name(n.clone()),
                DefinitionKey::Id(i) => w::DefinitionKey::Id(*i),
            })
            .collect::<Vec<_>>();
        Ok(server::definitions(&keys)?
            .into_iter()
            .map(|d| d.map(Into::into))
            .collect())
    }
    fn query(&self, q: Query) -> HostResult<Batch> {
        self.finish(Ok(()))?;
        batch(server::query_components(w::Query {
            component: q.component.0,
            after: q.after.get(),
            limit: q.limit,
            due: q.due,
            bounds: q.bounds.map(Into::into),
        })?)
    }
}
impl Host for GuestHost {
    fn events(&self, q: EventQuery) -> HostResult<Vec<Event>> {
        self.finish(Ok(()))?;
        let q = w::EventQuery {
            tick: q.tick,
            topic: q.topic,
            after: q.after,
            limit: q.limit,
        };
        Ok(server::events(q)?
            .into_iter()
            .map(|e| Event {
                sequence: e.sequence,
                topic: e.topic,
                payload: e.payload,
            })
            .collect())
    }
    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        self.finish(Ok(()))?;
        let positions = positions
            .iter()
            .copied()
            .map(Into::into)
            .collect::<Vec<_>>();
        Ok(server::terrain(&positions)?)
    }
    fn spatial(&self, requests: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        self.finish(Ok(()))?;
        let requests = requests
            .iter()
            .map(|q| w::SpatialQuery {
                component: q.component.0,
                bounds: q.bounds.into(),
                center: q.center.into(),
                radius: q.radius,
                membership: match q.membership {
                    Membership::All => w::Membership::All,
                    Membership::Edible => w::Membership::Edible,
                },
                after: q.after.map(EntityId::get),
                limit: q.limit,
            })
            .collect::<Vec<_>>();
        server::spatial(&requests)?.into_iter().map(batch).collect()
    }
    fn neighbors(&self, requests: &[NeighborRequest]) -> HostResult<Vec<EdgeMask>> {
        self.finish(Ok(()))?;
        let requests = requests
            .iter()
            .map(|r| w::NeighborRequest {
                bounds: r.bounds.into(),
                start: r.start.into(),
            })
            .collect::<Vec<_>>();
        server::neighbors(&requests)?
            .into_iter()
            .map(EdgeMask::from_bits)
            .collect()
    }

    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        self.finish(Ok(()))?;
        let requests = requests
            .iter()
            .map(|q| w::PathRequest {
                bounds: q.bounds.into(),
                start: q.start.into(),
                goal: q.goal.into(),
                max_nodes: q.max_nodes,
                max_steps: q.max_steps,
            })
            .collect::<Vec<_>>();
        Ok(server::paths(&requests)?
            .into_iter()
            .map(|out| match out {
                w::PathOutcome::Found(positions) => {
                    PathOutcome::Found(positions.into_iter().map(Into::into).collect())
                }
                w::PathOutcome::Budget => PathOutcome::Budget,
                w::PathOutcome::Unreachable => PathOutcome::Unreachable,
            })
            .collect())
    }
    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        self.finish(Ok(()))?;
        Ok(server::random(stream, counter)?)
    }
    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        self.finish(Ok(()))?;
        let receipt = server::submit(&self.encode(false, commands)?)?;
        Ok(Receipt {
            spawned: receipt
                .spawned
                .into_iter()
                .map(EntityId::new)
                .collect::<HostResult<_>>()?,
        })
    }
}
impl MigrationHost for GuestHost {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()> {
        self.finish(Ok(()))?;
        Ok(server::submit_migration(&self.encode(true, commands)?)?)
    }
}
