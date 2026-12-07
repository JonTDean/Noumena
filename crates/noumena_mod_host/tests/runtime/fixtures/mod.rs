pub mod faults;
pub mod packages;
pub mod store;
mod wat;
pub use wat::*;

use std::cell::Cell;

use noumena_mod_host::runtime::{
    Diagnostic, HostSlot, InvocationHost, InvocationMeta, Runtime, deterministic_random,
};
use noumena_mod_sdk::{
    Batch, Bounds, Context, Coord, EntityId, FaultCode, Host, HostError, HostResult, PathOutcome,
    PathRequest, PlanHost, Query, Receipt, SpatialQuery, WorldInfo,
    abi::{Command, Record, encode_records},
    guest::{Event, EventQuery},
    schema::{Definition, DefinitionKey, DefinitionKind},
};

pub struct TestHost {
    pub population: Vec<[u8; 256]>,
    /// Plan-level reads and spatial calls that reached the host.
    pub reads: Cell<usize>,
    pub staged_spawns: usize,
    pub staged_migrations: usize,
    pub panic_on_context: bool,
}

impl TestHost {
    pub fn with_population(count: usize) -> Self {
        Self {
            population: vec![[0xA5; 256]; count],
            reads: Cell::new(0),
            staged_spawns: 0,
            staged_migrations: 0,
            panic_on_context: false,
        }
    }
}

impl PlanHost for TestHost {
    fn context(&self) -> HostResult<Context> {
        assert!(!self.panic_on_context, "simulated host callback panic");
        self.reads.set(self.reads.get() + 1);
        Ok(Context { seed: 42, tick: 7 })
    }

    fn world(&self) -> HostResult<WorldInfo> {
        let extent = Bounds {
            min: Coord { x: 0, y: 0, z: 0 },
            max: Coord {
                x: 64,
                y: 64,
                z: 16,
            },
        };
        Ok(WorldInfo {
            extent,
            habitat: Some(extent),
            active: None,
        })
    }

    fn definitions(&self, keys: &[DefinitionKey]) -> HostResult<Vec<Option<Definition>>> {
        self.reads.set(self.reads.get() + 1);
        Ok(keys
            .iter()
            .map(|key| match key {
                DefinitionKey::Id(0) => Some(Definition {
                    id: 0,
                    name: "base:event".to_owned(),
                    kind: DefinitionKind::Event,
                }),
                DefinitionKey::Name(name) if name == "base:event" => Some(Definition {
                    id: 0,
                    name: name.clone(),
                    kind: DefinitionKind::Event,
                }),
                _ => None,
            })
            .collect())
    }

    fn query(&self, query: Query) -> HostResult<Batch> {
        self.reads.set(self.reads.get() + 1);
        query.validate()?;
        let bytes = encode_records(
            query.component,
            1,
            &[Record {
                entity: EntityId::new(1)?,
                payload: &[1, 2, 3, 4],
            }],
        )?;
        Ok(Batch { bytes, next: None })
    }
}

impl Host for TestHost {
    fn events(&self, query: EventQuery) -> HostResult<Vec<Event>> {
        if query.tick == 999 {
            return Err(HostError::new(FaultCode::Unavailable, "tick not retained"));
        }
        Ok(vec![Event {
            sequence: 1,
            topic: query.topic.unwrap_or(0),
            payload: vec![9, 8],
        }])
    }

    fn terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        Ok(positions.iter().map(|c| (c.x as u32) ^ 0x10).collect())
    }

    fn spatial(&self, queries: &[SpatialQuery]) -> HostResult<Vec<Batch>> {
        self.reads.set(self.reads.get() + 1);
        let mut out = Vec::with_capacity(queries.len());
        for q in queries {
            q.after_bound()?;
            let bytes = encode_records(q.component, 1, &[])?;
            out.push(Batch { bytes, next: None });
        }
        Ok(out)
    }

    fn paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        Ok(requests
            .iter()
            .map(|r| PathOutcome::Found(vec![r.start, r.goal]))
            .collect())
    }

    fn random(&self, stream: u64, counter: u64) -> HostResult<u64> {
        Ok(deterministic_random(
            42, "demo:mod", "sys", 7, stream, counter,
        ))
    }

    fn submit(&mut self, commands: &[Command<'_>]) -> HostResult<Receipt> {
        let mut spawned = Vec::new();
        for cmd in commands {
            if let Command::Spawn { component, .. } = cmd {
                if component.0 == u32::MAX {
                    return Err(HostError::new(FaultCode::InvalidId, "unknown component"));
                }
                self.staged_spawns += 1;
                spawned.push(EntityId::new(self.staged_spawns as u64)?);
            }
        }
        Ok(Receipt { spawned })
    }
}

impl InvocationHost for TestHost {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()> {
        for cmd in commands {
            match cmd {
                Command::Put { .. } | Command::Remove { .. } => self.staged_migrations += 1,
                _ => {
                    return Err(HostError::new(
                        FaultCode::ReadOnly,
                        "disallowed migration op",
                    ));
                }
            }
        }
        Ok(())
    }

    fn begin(&mut self, _: InvocationMeta<'_>) {}

    fn validate(&mut self) -> HostResult<()> {
        Ok(())
    }

    fn commit(&mut self) {}

    fn abort(&mut self) {
        self.staged_spawns = 0;
        self.staged_migrations = 0;
    }
}

/// Plans, commits the plan and runs one tick; returns the run's faults.
pub fn step<H: InvocationHost>(
    runtime: &mut Runtime<H>,
    slot: &mut HostSlot<H>,
    tick: u64,
) -> Vec<Diagnostic> {
    let pass = runtime.plan(slot, tick).expect("occupied slot");
    let planned = runtime.commit_plan(pass).expect("a fresh plan");
    runtime.run(slot, planned).expect("occupied slot")
}
