//! The engine's own allocation failing depends on the machine, so it is never a rule's fault:
//! as rules initialize, plan or run, the scheduler returns it as an engine error, disabling
//! nothing and committing nothing. A guest's store failing to set up stands in for it.
use crate::fixtures::packages::{Pkg, load, system};
use crate::fixtures::store::StoreHost;
use crate::fixtures::{STUB_ENTRYPOINTS, server_wat};
use noumena_mod_host::runtime::{
    CompiledMod, HostSlot, PackageRule, PhaseKind, Runtime, SandboxEngine, StoreOptions,
    SystemStatus,
};
use noumena_mod_sdk::{FaultCode, HostError};

/// A guest for `t.p` whose runs keep one byte of state, and whose store fails to set up, as
/// the host running out of memory would, in `failing`.
fn rule(engine: &SandboxEngine, failing: PhaseKind) -> PackageRule<StoreHost> {
    let run = "(func (export \"run\") (param i32 i32 i32 i32) (result i32)
        (call $pub_state (i32.const 0) (i32.const 1)))";
    let wasm = server_wat("", "", "", "", &format!("{STUB_ENTRYPOINTS} {run}"), None);
    let options = StoreOptions {
        fail_setup: Some(failing),
        ..StoreOptions::default()
    };
    let compiled = CompiledMod::compile(engine, &wasm).expect("compile guest");
    PackageRule::guest(&compiled.with_options(options)).expect("prepared guest")
}

/// What the runtime and its host hold: the system's status, the package's state and the
/// host's commits.
fn held(runtime: &Runtime<StoreHost>, slot: &HostSlot<StoreHost>) -> String {
    let state = runtime.state();
    let commits = slot.as_ref().expect("the host is never lost").commits;
    format!(
        "{:?} {:?} {commits}",
        state.system("t.p:x"),
        state.package("t.p")
    )
}

/// Initializes, plans and runs one tick until a pass fails, returning that pass, its error,
/// and what was held before it.
fn first_failure(
    runtime: &mut Runtime<StoreHost>,
    slot: &mut HostSlot<StoreHost>,
) -> (PhaseKind, HostError, String) {
    let before = held(runtime, slot);
    let faults = match runtime.initialize(slot, 0) {
        Err(error) => return (PhaseKind::Initialize, error, before),
        Ok(faults) => faults,
    };
    assert_eq!(faults, []);
    let before = held(runtime, slot);
    let pass = match runtime.plan(slot, 1) {
        Err(error) => return (PhaseKind::Plan, error, before),
        Ok(pass) => pass,
    };
    let planned = runtime.commit_plan(pass).expect("a fresh plan");
    let error = runtime.run(slot, planned).expect_err("the run fails");
    (PhaseKind::RunSystem, error, before)
}

#[test]
fn the_engines_own_allocation_failing_is_an_engine_error_never_a_fault() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    for failing in [PhaseKind::Initialize, PhaseKind::Plan, PhaseKind::RunSystem] {
        let set = load(&[Pkg::new("t.p", &system("t.p:x", "plants", ""))]);
        let systems = (set.systems().iter())
            .map(|id| (id.clone(), set.system(id).expect("scheduled system").phase))
            .collect();
        let rules = vec![("t.p".into(), rule(&engine, failing))];
        let mut runtime = Runtime::new(rules, systems).expect("runtime");
        let mut slot = HostSlot::new(StoreHost::new(set, 0));
        let (failed, error, before) = first_failure(&mut runtime, &mut slot);
        assert_eq!(failed, failing);
        assert_eq!(held(&runtime, &slot), before, "{failing:?}");
        assert_eq!(error.code, FaultCode::Memory, "{failing:?}");
        let status = runtime.state().system("t.p:x");
        assert_eq!(status, Some(SystemStatus::Enabled), "{failing:?}");
    }
}
