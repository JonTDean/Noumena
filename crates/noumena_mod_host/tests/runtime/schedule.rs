//! Scheduling through native rules: systems run in the package set's order, replaced systems
//! never run, and a fault disables only its own system and keeps committed package state, while
//! an unavailable read is no fault.
use crate::fixtures::{
    packages::{Ignored, Pkg, Scripted, load, system},
    step,
    store::StoreHost,
};
use noumena_mod_host::{
    package::{PackageSet, Phase},
    runtime::{HostSlot, NativeRule, Runtime, SandboxEngine, SystemStatus},
};
use noumena_mod_sdk::{FaultCode, HostResult};
use std::collections::BTreeMap;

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
    let (seed, first_fault) = (
        runtime.state().system("t.a:seed"),
        disabled(FaultCode::Footprint, 1),
    );
    assert_eq!(seed, first_fault, "a later fault never rewrites it");
    // No tick commits its plan twice, and only the latest committed plan runs.
    let protocol = |code| code == FaultCode::Protocol;
    assert!(protocol(runtime.commit_plan(stale).unwrap_err().code));
    assert!(protocol(runtime.run(&mut slot, one).unwrap_err().code));
    let ran = runtime.run(&mut slot, two).expect("planned tick");
    assert!(ran.is_empty());
}

#[test]
fn a_partly_run_plan_is_never_abandoned_for_a_later_one() {
    let (mut runtime, mut slot) = runtime(Scripted::default(), Scripted::default());
    let pass = runtime.plan(&mut slot, 1).expect("occupied slot");
    let planned = runtime.commit_plan(pass).expect("a fresh plan");
    // A plan not yet started may still give way, as above; once started it must finish.
    for (index, phase) in Phase::ALL.into_iter().enumerate() {
        if index > 0 {
            let later = runtime.plan(&mut slot, 2).expect("occupied slot");
            let refused = runtime.commit_plan(later).unwrap_err();
            assert_eq!(refused.code, FaultCode::Protocol, "{index} phases run");
        }
        let ran = runtime.run_phase(&mut slot, &planned, phase);
        ran.expect("the next phase");
    }
    let pass = runtime.plan(&mut slot, 2).expect("occupied slot");
    let later = runtime.commit_plan(pass);
    assert!(later.is_ok(), "a fully run plan gives way");
}

#[test]
fn every_phase_runs_once_in_tick_order_and_none_is_skipped() {
    let rule = Scripted::default();
    // Another runtime's plan for the same tick carries no phases of its own to rerun.
    let (mut other, mut other_slot) = runtime(Scripted::default(), Scripted::default());
    let (mut runtime, mut slot) = runtime(rule.clone(), rule.clone());
    let pass = runtime.plan(&mut slot, 1).expect("occupied slot");
    let planned = runtime.commit_plan(pass).expect("a fresh plan");
    let foreign = (other.plan(&mut other_slot, 1)).and_then(|pass| other.commit_plan(pass));
    let foreign = foreign.expect("a fresh plan");
    let mut run = |planned, phase| runtime.run_phase(&mut slot, planned, phase);
    let refused = |result: HostResult<Vec<_>>| result.unwrap_err().code == FaultCode::Protocol;
    assert!(
        refused(run(&planned, Phase::Animals)),
        "no phase is skipped"
    );
    let plants = run(&planned, Phase::Plants).expect("the first phase");
    assert!(plants.is_empty());
    assert!(!rule.log.lock().unwrap().contains(&"t.b:graze".to_owned()));
    assert!(refused(run(&foreign, Phase::Plants)), "nor rerun");
    for phase in [Phase::Animals, Phase::Liquids, Phase::Lifecycle] {
        assert!(run(&foreign, phase).expect("the next phase").is_empty());
    }
    assert!(refused(run(&planned, Phase::Lifecycle)));
    assert_eq!(rule.log.lock().unwrap().len(), 4, "each system once");
}

#[test]
fn an_unavailable_read_is_an_ordinary_outcome_for_native_rules() {
    let rule = Scripted {
        ignore: Some(Ignored::Unavailable),
        ..Scripted::default()
    };
    let (mut runtime, mut slot) = runtime(rule, Scripted::default());
    assert!(step(&mut runtime, &mut slot, 1).is_empty());
    assert_eq!(runtime.state().package("t.a"), Some(&[0, 1, 2][..]));
}

#[test]
fn a_footprint_rejected_at_admission_faults_only_when_the_plan_commits() {
    let (mut runtime, mut slot) = runtime(Scripted::default(), Scripted::default());
    let mut pass = runtime.plan(&mut slot, 1).expect("occupied slot");
    assert!(pass.reject("t.a:seed", FaultCode::Footprint, "outside the world"));
    assert!(!pass.reject("t.a:seed", FaultCode::Footprint, "again"));
    assert!(!pass.reject("t.a:grow", FaultCode::Footprint, "a replaced system"));
    let planned: Vec<_> = pass
        .footprints()
        .iter()
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(planned, ["t.a:zeta", "t.b:grow", "t.b:graze"]);
    assert_eq!(
        runtime.state().system("t.a:seed"),
        Some(SystemStatus::Enabled)
    );
    let planned = runtime.commit_plan(pass).expect("a fresh plan");
    assert_eq!(
        runtime.state().system("t.a:seed"),
        disabled(FaultCode::Footprint, 1)
    );
    assert_eq!(
        runtime.run(&mut slot, planned).expect("planned tick").len(),
        0
    );
}

#[path = "lifecycle/restore/state.rs"]
mod restore;
