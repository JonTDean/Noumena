//! Scheduling through native rules: systems run in the package set's order, replaced systems
//! never run, and a fault disables only its own system and keeps committed package state.
use crate::fixtures::{
    packages::{Pkg, load, system},
    step,
    store::StoreHost,
};
use noumena_mod_host::{
    package::PackageSet,
    runtime::{HostSlot, NativeRule, Runtime, SandboxEngine, SystemStatus},
};
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, FaultCode, Host, HostError, HostResult, MigrationHost, PlanHost,
    Query, Rule, abi::Command,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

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

/// `t.a` has `seed`, `zeta` and `grow` (after `seed`); `t.b` grazes and replaces `t.a:grow`.
fn packages() -> PackageSet {
    let a = [
        system("t.a:seed", "plants", ""),
        system("t.a:zeta", "plants", ""),
        system("t.a:grow", "plants", "after = ['t.a:seed']"),
    ]
    .concat();
    let b = [
        system("t.b:graze", "animals", ""),
        system("t.b:grow", "plants", "replaces = ['t.a:grow']"),
    ]
    .concat();
    let mut pb = Pkg::new("t.b", &b);
    pb.manifest = "dependencies = { 't.a' = '*' }";
    load(&[Pkg::new("t.a", &a), pb])
}

pub(crate) fn runtime(a: Scripted, b: Scripted) -> (Runtime<StoreHost>, HostSlot<StoreHost>) {
    let set = packages();
    let natives: BTreeMap<String, NativeRule> = BTreeMap::from([
        ("t.a".into(), Box::new(a) as NativeRule),
        ("t.b".into(), Box::new(b) as _),
    ]);
    let engine = SandboxEngine::new().expect("sandbox engine");
    let mut runtime = Runtime::from_package_set(&engine, &set, natives).expect("runtime");
    let mut slot = HostSlot::new(StoreHost::new(set, 0));
    runtime.initialize(&mut slot, 0).expect("occupied slot");
    (runtime, slot)
}

fn disabled(code: FaultCode, tick: u64) -> Option<SystemStatus> {
    Some(SystemStatus::Disabled { code, tick })
}

#[test]
fn systems_run_in_schedule_order_and_replaced_systems_never_run() {
    let mut logs = Vec::new();
    for _ in 0..2 {
        let rule = Scripted::default();
        let (mut runtime, mut slot) = runtime(rule.clone(), rule.clone());
        assert!(step(&mut runtime, &mut slot, 1).is_empty());
        let schedule = slot.as_ref().unwrap().set.systems().to_vec();
        let log = rule.log.lock().unwrap().clone();
        assert_eq!(log, schedule);
        assert!(log.contains(&"t.b:grow".to_owned()) && !log.contains(&"t.a:grow".to_owned()));
        logs.push(log);
    }
    assert_eq!(logs[0], logs[1], "ties break the same way on every load");
}

#[test]
fn a_failed_initialization_disables_only_its_package() {
    let broken = Scripted {
        fail_init: true,
        ..Scripted::default()
    };
    let (mut runtime, mut slot) = runtime(broken.clone(), Scripted::default());
    let state = runtime.state();
    assert_eq!(state.package("t.a"), Some(&[][..]));
    assert_eq!(
        state.system("t.a:seed"),
        disabled(FaultCode::InvalidTransition, 0)
    );
    assert_eq!(state.system("t.b:grow"), Some(SystemStatus::Enabled));
    assert!(step(&mut runtime, &mut slot, 1).is_empty());
    assert!(broken.log.lock().unwrap().is_empty());
}

#[test]
fn a_fault_keeps_committed_package_state_and_skips_only_that_system() {
    let a = Scripted {
        fail_run: Some("t.a:zeta"),
        ..Scripted::default()
    };
    let (mut runtime, mut slot) = runtime(a.clone(), Scripted::default());
    let faults = step(&mut runtime, &mut slot, 1);
    assert_eq!(faults.len(), 1);
    assert_eq!(
        runtime.state().system("t.a:zeta"),
        disabled(FaultCode::InvalidId, 1)
    );
    // `seed` committed [0] -> [0, 1]; `zeta` faulted without changing it.
    assert_eq!(runtime.state().package("t.a"), Some(&[0, 1][..]));
    a.log.lock().unwrap().clear();
    assert!(step(&mut runtime, &mut slot, 2).is_empty());
    assert_eq!(runtime.state().package("t.a"), Some(&[0, 1, 2][..]));
    assert_eq!(*a.log.lock().unwrap(), ["t.a:seed"]);
}

#[test]
fn plan_faults_take_effect_only_when_committed_and_the_first_fault_stands() {
    let a = Scripted {
        fail_plan: Some("t.a:seed"),
        ..Scripted::default()
    };
    let (mut runtime, mut slot) = runtime(a, Scripted::default());
    let mut plan = |tick| runtime.plan(&mut slot, tick).expect("occupied slot");
    let (first, second, stale) = (plan(1), plan(2), plan(2));
    assert_eq!((first.faults().len(), first.footprints().len()), (1, 3));
    let enabled = Some(SystemStatus::Enabled);
    assert_eq!(runtime.state().system("t.a:seed"), enabled);
    let one = runtime.commit_plan(first).expect("first plan");
    let two = runtime.commit_plan(second).expect("later plan");
    let seed = runtime.state().system("t.a:seed");
    assert_eq!(
        seed,
        disabled(FaultCode::Footprint, 1),
        "a later fault never rewrites it"
    );
    // No tick commits its plan twice, and only the latest committed plan runs.
    assert_eq!(
        runtime.commit_plan(stale).unwrap_err().code,
        FaultCode::Protocol
    );
    assert_eq!(
        runtime.run(&mut slot, one).unwrap_err().code,
        FaultCode::Protocol
    );
    assert!(
        runtime
            .run(&mut slot, two)
            .expect("planned tick")
            .is_empty()
    );
}
