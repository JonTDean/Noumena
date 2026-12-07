//! Package sets written to a temporary directory and loaded through the real loader, and native
//! rules that tests script: `Scripted` for whole packages, `Probe` for a one-system package.
use super::{step, store::StoreHost};
use noumena_mod_host::{
    package::PackageSet,
    runtime::{HostSlot, PackageRule, Runtime},
};
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, FaultCode, Host, HostError, HostResult, MigrationHost, PlanHost,
    Query, Rule, abi::Command, schema::DefinitionKey,
};
use std::{
    fs,
    sync::{Arc, Mutex},
};

/// One package: its ID, extra manifest lines (dependencies), `[[systems]]` tables, data
/// definitions and an optional server component.
pub struct Pkg<'a> {
    pub id: &'a str,
    pub manifest: &'a str,
    pub systems: &'a str,
    pub data: &'a str,
    pub server: Option<&'a [u8]>,
}

impl<'a> Pkg<'a> {
    pub fn new(id: &'a str, systems: &'a str) -> Self {
        Self {
            id,
            manifest: "",
            systems,
            data: "",
            server: None,
        }
    }
}

pub fn load(packages: &[Pkg<'_>]) -> PackageSet {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut roots = Vec::new();
    for pkg in packages {
        let root = dir.path().join(pkg.id);
        fs::create_dir_all(&root).expect("package dir");
        let mut manifest = format!(
            "id = '{}'\nversion = '1.0.0'\napi = {{ major = 0, minor = 1 }}\n{}\n",
            pkg.id, pkg.manifest
        );
        if !pkg.data.is_empty() {
            manifest.push_str("data = ['data.toml']\n");
            fs::write(root.join("data.toml"), pkg.data).expect("data file");
        }
        if let Some(server) = pkg.server {
            manifest.push_str("server = 'server.wasm'\n");
            fs::write(root.join("server.wasm"), server).expect("server file");
        }
        manifest.push_str(pkg.systems);
        fs::write(root.join("package.toml"), manifest).expect("manifest");
        roots.push(root);
    }
    PackageSet::load(&roots).expect("valid package set")
}

/// A `[[systems]]` table.
pub fn system(id: &str, phase: &str, extra: &str) -> String {
    format!("\n[[systems]]\nid = '{id}'\nphase = '{phase}'\n{extra}\n")
}

pub type RunFn = Box<dyn Fn(&mut dyn Host) -> HostResult<Vec<u8>> + Send + Sync>;

/// One system, `t.p:x`, whose run is `run` and whose plan is `plan`.
pub struct Probe {
    pub run: RunFn,
    pub plan: Vec<Chunk>,
}

impl Rule for Probe {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }
    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(self.plan.clone())
    }
    fn run(&self, host: &mut dyn Host, _: &str, _: &[u8]) -> HostResult<Vec<u8>> {
        (self.run)(host)
    }
    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, _: &[u8]) -> HostResult<Vec<u8>> {
        unreachable!("not reloaded in these tests")
    }
}

pub fn probe(probe: Probe) -> (Runtime<StoreHost>, HostSlot<StoreHost>) {
    let set = load(&[Pkg::new("t.p", &system("t.p:x", "plants", ""))]);
    let rule = PackageRule::Native(Box::new(probe));
    let systems = (set.systems().iter())
        .map(|id| (id.clone(), set.system(id).expect("scheduled system").phase))
        .collect();
    let mut runtime = Runtime::new(vec![("t.p".into(), rule)], systems).unwrap();
    let mut slot = HostSlot::new(StoreHost::new(set, 0));
    runtime.initialize(&mut slot, 0).expect("occupied slot");
    (runtime, slot)
}

/// A rule body that makes one host call, ignores its result and succeeds.
pub fn ignore<T>(_: HostResult<T>) -> HostResult<Vec<u8>> {
    Ok(Vec::new())
}

/// A rule body making `calls` lookups of one `len`-byte definition name, then returning an
/// `output`-byte state.
pub fn lookups(
    len: usize,
    calls: usize,
    output: usize,
) -> impl Fn(&mut dyn Host) -> HostResult<Vec<u8>> + Send + Sync + 'static {
    let keys = vec![DefinitionKey::Name("n".repeat(len))];
    move |h: &mut dyn Host| {
        (0..calls).try_for_each(|_| h.definitions(&keys).map(drop))?;
        Ok(vec![0; output])
    }
}

/// The fault code of running `run` once, or `None` when it commits.
pub fn run_code(
    run: impl Fn(&mut dyn Host) -> HostResult<Vec<u8>> + Send + Sync + 'static,
) -> Option<FaultCode> {
    let (mut runtime, mut slot) = probe(Probe {
        run: Box::new(run),
        plan: Vec::new(),
    });
    step(&mut runtime, &mut slot, 1)
        .first()
        .map(|fault| fault.code)
}

/// What a scripted rule asks of the host and then ignores before succeeding.
#[derive(Clone, Copy)]
pub(crate) enum Ignored {
    /// An invalid command: a write fault.
    Submit,
    /// A query with a zero limit: a read fault.
    BadQuery,
    /// A service this host lacks: an ordinary outcome, not a fault.
    Unavailable,
}

/// Logs each system it runs and appends one byte to the package state. `fail_run`,
/// `fail_plan` and `fail_init` script faults; `ignore` makes a host call and ignores its error;
/// `panic` panics inside the rule.
#[derive(Clone, Default)]
pub(crate) struct Scripted {
    pub log: Arc<Mutex<Vec<String>>>,
    pub fail_run: Option<&'static str>,
    pub fail_plan: Option<&'static str>,
    pub fail_init: bool,
    pub ignore: Option<Ignored>,
    pub panic: bool,
}

impl Rule for Scripted {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        match self.fail_init {
            true => Err(HostError::new(FaultCode::InvalidTransition, "scripted")),
            false => Ok(vec![0]),
        }
    }

    fn plan(&self, _: &dyn PlanHost, system: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        match self.fail_plan == Some(system) {
            true => Err(HostError::new(FaultCode::Footprint, "scripted")),
            false => Ok(Vec::new()),
        }
    }

    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        self.log.lock().unwrap().push(system.to_owned());
        assert!(!self.panic, "scripted native panic");
        let component = ComponentId(u32::MAX);
        let _ = match self.ignore {
            Some(Ignored::Submit) => host
                .submit(&[Command::Spawn {
                    component,
                    payload: &[],
                }])
                .map(drop),
            Some(Ignored::BadQuery) => {
                let after = EntityId::new(1)?;
                let query = Query {
                    component,
                    after,
                    limit: 0,
                    due: None,
                    bounds: None,
                };
                host.query(query).map(drop)
            }
            Some(Ignored::Unavailable) => host.terrain(&[]).map(drop),
            None => Ok(()),
        };
        if self.fail_run == Some(system) {
            return Err(HostError::new(FaultCode::InvalidId, "scripted"));
        }
        Ok([state, &[state.len() as u8]].concat())
    }

    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, _: &[u8]) -> HostResult<Vec<u8>> {
        unreachable!("not reloaded in these tests")
    }
}
