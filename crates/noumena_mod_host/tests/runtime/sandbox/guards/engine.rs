//! The engine's own allocation failing depends on the machine, so it is never a rule's fault:
//! as rules initialize, plan or run, the scheduler returns it as an engine error, disabling
//! nothing and committing nothing.
use crate::fixtures::packages::{Pkg, load, system};
use crate::fixtures::store::StoreHost;
use noumena_mod_host::runtime::{HostSlot, PackageRule, Runtime, SystemStatus};
use noumena_mod_sdk::{Chunk, FaultCode, Host, HostResult, MigrationHost, PlanHost, Rule};

/// A rule each of whose invocations reads the context, failing as its host does.
struct Reads;

impl Rule for Reads {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        host.context().map(|_| Vec::new())
    }
    fn plan(&self, host: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        host.context().map(|_| Vec::new())
    }
    fn run(&self, host: &mut dyn Host, _: &str, _: &[u8]) -> HostResult<Vec<u8>> {
        host.context().map(|_| vec![1])
    }
    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, _: &[u8]) -> HostResult<Vec<u8>> {
        unreachable!("not reloaded")
    }
}

/// Whether the host is out of memory from now on.
fn starve(slot: &mut HostSlot<StoreHost>, starved: bool) {
    slot.as_mut().expect("the host is never lost").out_of_memory = starved;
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

#[test]
fn the_hosts_own_allocation_failing_is_an_engine_error_never_a_fault() {
    let set = load(&[Pkg::new("t.p", &system("t.p:x", "plants", ""))]);
    let systems = (set.systems().iter())
        .map(|id| (id.clone(), set.system(id).expect("scheduled system").phase))
        .collect();
    let rule = PackageRule::Native(Box::new(Reads));
    let mut runtime = Runtime::new(vec![("t.p".into(), rule)], systems).expect("runtime");
    let mut slot = HostSlot::new(StoreHost::new(set, 0));
    let mut refused = Vec::new();
    // Each pass once starved, then again fed.
    let before = held(&runtime, &slot);
    starve(&mut slot, true);
    refused.push(runtime.initialize(&mut slot, 0).expect_err("initialize"));
    assert_eq!(held(&runtime, &slot), before, "initialize");
    starve(&mut slot, false);
    assert_eq!(runtime.initialize(&mut slot, 0).expect("initialize"), []);
    let before = held(&runtime, &slot);
    starve(&mut slot, true);
    refused.push(runtime.plan(&mut slot, 1).expect_err("plan"));
    assert_eq!(held(&runtime, &slot), before, "plan");
    starve(&mut slot, false);
    let pass = runtime.plan(&mut slot, 1).expect("plan");
    let planned = runtime.commit_plan(pass).expect("a fresh plan");
    starve(&mut slot, true);
    refused.push(runtime.run(&mut slot, planned).expect_err("run"));
    assert_eq!(held(&runtime, &slot), before, "run");
    for error in refused {
        assert_eq!(error.code, FaultCode::Memory);
        assert!(
            error.message.contains("host out of memory"),
            "{}",
            error.message
        );
    }
    let status = runtime.state().system("t.p:x");
    assert_eq!(status, Some(SystemStatus::Enabled));
}
