//! A native test mod, `t.m`, installed over the engine adapter in a small world. Its plants
//! systems `far` and `sow` and its animals system `graze` log each run and append the tick to
//! the package state; `sow` also spawns one `t.m:note`, and `graze` appends 100 plus the notes
//! it finds instead. Its package is written by [`crate::package`].
use crate::package::write_test_mod;
use bevy_app::App;
use noumena_mod_host::{
    package::PackageSet,
    runtime::{NativeRule, Runtime, SandboxEngine},
};
use noumena_mod_sdk::{
    Chunk, ComponentId, Coord, EntityId, FaultCode, Host, HostError, HostResult, MigrationHost,
    PlanHost, Query, Rule,
    abi::{Command, Records},
    schema::DefinitionKey,
};
pub use noumena_sim::ecology::EcologyPlugin;
use noumena_sim::{ModPlugin, SimPlugin, TickPacing, WorldPlugin, install_mods};
use noumena_world::WorldConfig;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

pub const SEED: u64 = 7;
/// Each run as (tick, system); footprints by system; a system whose plan fails; a system and the
/// code its run fails with; whether `sow` spawns nothing; whether it also edits terrain; whether
/// every system leaves package state unchanged; whether `sow` also spawns a fern record and
/// `graze` reads ferns instead of notes; and a native entity `sow` also touches, and how.
#[derive(Clone, Default)]
pub struct TestMod {
    pub log: Arc<Mutex<Vec<(u64, String)>>>,
    pub footprints: BTreeMap<&'static str, Vec<Chunk>>,
    pub fail_plan: Option<&'static str>,
    pub fail_run: Option<(&'static str, FaultCode)>,
    pub quiet: bool,
    pub terraform: bool,
    pub silent: bool,
    pub fern: bool,
    pub target: Option<(u64, Touch)>,
}

/// How `sow` touches its target on its first tick: putting a note on it, or despawning it.
#[derive(Clone, Copy, Debug)]
pub enum Touch {
    Put,
    Despawn,
}

impl TestMod {
    pub fn runs(&self) -> Vec<(u64, String)> {
        self.log.lock().unwrap().clone()
    }

    fn append(&self, state: &[u8], byte: u8) -> Vec<u8> {
        match self.silent {
            true => state.to_vec(),
            false => [state, &[byte]].concat(),
        }
    }
}

impl Rule for TestMod {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }

    fn plan(&self, _: &dyn PlanHost, system: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        if self.fail_plan == Some(system) {
            return Err(HostError::new(FaultCode::InvalidId, "scripted plan"));
        }
        Ok(self.footprints.get(system).cloned().unwrap_or_default())
    }

    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        let tick = host.context()?.tick;
        self.log.lock().unwrap().push((tick, system.to_owned()));
        if let Some((_, code)) = self.fail_run.filter(|(failing, _)| *failing == system) {
            return Err(HostError::new(code, "scripted run"));
        }
        let (component, fern) = (named(host, "t.m:note")?, named(host, "t.m:fern")?);
        if system == "t.m:sow" && !self.quiet {
            let payload = &[tick as u8; 8];
            let mut batch = vec![Command::Spawn { component, payload }];
            let (position, tile) = (Coord { x: 0, y: 0, z: 0 }, 0);
            if self.terraform {
                batch.push(Command::Terrain { position, tile });
            }
            if self.fern {
                let payload = &[0; 40];
                batch.push(Command::Spawn {
                    component: fern,
                    payload,
                });
            }
            if let Some((raw, touch)) = self.target.filter(|_| tick == 1) {
                let entity = EntityId::new(raw)?;
                batch.push(match touch {
                    Touch::Put => Command::Put {
                        entity,
                        component,
                        payload,
                    },
                    Touch::Despawn => Command::Despawn { entity },
                });
            }
            host.submit(&batch)?;
        }
        let component = if self.fern { fern } else { component };
        if system == "t.m:graze" {
            let (after, limit, due, bounds) = (EntityId::START, 64, None, None);
            let found = host.query(Query {
                component,
                after,
                limit,
                due,
                bounds,
            })?;
            let notes = Records::decode(&found.bytes)?.iter().len();
            return Ok(self.append(state, 100 + notes as u8));
        }
        Ok(self.append(state, tick as u8))
    }

    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, s: &[u8]) -> HostResult<Vec<u8>> {
        Ok(s.to_vec())
    }
}

/// Stands in for the base package's rules, which land later.
pub struct Inert;

impl Rule for Inert {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }

    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }

    fn run(&self, _: &mut dyn Host, _: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        Ok(state.to_vec())
    }

    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, s: &[u8]) -> HostResult<Vec<u8>> {
        Ok(s.to_vec())
    }
}

fn named(host: &(impl PlanHost + ?Sized), name: &str) -> HostResult<ComponentId> {
    let found = host.definitions(&[DefinitionKey::Name(name.into())])?;
    Ok(ComponentId(
        found[0].as_ref().expect("a defined component").id,
    ))
}

fn packages() -> PackageSet {
    let dir = tempfile::tempdir().expect("temp dir");
    PackageSet::load(&[write_test_mod(dir.path())]).expect("valid package set")
}

/// A 4 by 4 chunk world with `rule` installed as `t.m`.
pub fn app(rule: impl Rule + Send + Sync + 'static) -> App {
    let config = WorldConfig {
        width: 128,
        depth: 128,
        ..WorldConfig::default()
    };
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed: SEED,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        WorldPlugin { seed: SEED, config },
        ModPlugin,
    ));
    install(&mut app, rule);
    app
}

/// Installs a fresh runtime with `rule` as `t.m`, replacing any installed one.
pub fn install(app: &mut App, rule: impl Rule + Send + Sync + 'static) {
    let faults = try_install(app, rule);
    assert!(faults.is_empty(), "{faults:?}");
}

/// Installs as [`install`] does, returning each fault initializing raised, by code and message.
pub fn try_install(
    app: &mut App,
    rule: impl Rule + Send + Sync + 'static,
) -> Vec<(FaultCode, String)> {
    let set = packages();
    let engine = SandboxEngine::new().expect("sandbox engine");
    let natives = BTreeMap::from([("t.m".to_owned(), Box::new(rule) as NativeRule)]);
    let runtime = Runtime::from_package_set(&engine, &set, natives).expect("runtime");
    let faults = install_mods(app.world_mut(), runtime, Arc::new(set)).expect("installed");
    faults
        .into_iter()
        .map(|fault| (fault.code, fault.message))
        .collect()
}
