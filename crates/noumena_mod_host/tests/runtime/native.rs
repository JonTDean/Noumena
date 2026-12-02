//! Native rules meet the guest's guarantees: an ignored fault or a panic commits nothing; a
//! host panic or a missing host is an engine failure, never a mod fault.
use crate::{
    fixtures::{
        packages::{Probe, RunFn, ignore, probe},
        step,
        store::StoreHost,
    },
    schedule::{Ignored, Scripted, runtime},
};
use noumena_mod_host::runtime::{HostSlot, SystemStatus};
use noumena_mod_sdk::{FaultCode, Host};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn native_rules_cannot_commit_after_ignoring_a_host_error_or_panicking() {
    let ignoring = |ignored| Scripted {
        ignore: Some(ignored),
        ..Scripted::default()
    };
    let panics = Scripted {
        panic: true,
        ..Scripted::default()
    };
    for (rule, code) in [
        (ignoring(Ignored::Submit), FaultCode::InvalidId),
        (ignoring(Ignored::BadQuery), FaultCode::Limit),
        (panics, FaultCode::Trap),
    ] {
        let (mut runtime, mut slot) = runtime(rule, Scripted::default());
        let before = runtime.state().package("t.a").unwrap().to_vec();
        let faults = step(&mut runtime, &mut slot, 1);
        assert!(faults.iter().all(|f| f.code == code && f.package == "t.a"));
        assert_eq!(faults.len(), 2, "both active t.a systems fault");
        assert_eq!(runtime.state().package("t.a"), Some(&before[..]));
        let host = slot.as_ref().expect("the host is never lost");
        assert_eq!(host.store.live_entity_count(), 0);
        assert_eq!(
            host.commits, 4,
            "two initializations and t.b's two runs, nothing from t.a"
        );
    }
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
fn host_failures_are_engine_errors_never_mod_faults() {
    // A refused validation aborts the invocation and disables the system with the host's code.
    let (mut runtime, mut slot) = probe(Probe {
        run: Box::new(|_| Ok(vec![1])),
        plan: Vec::new(),
    });
    slot.as_mut().unwrap().fail_validate = true;
    assert_eq!(
        step(&mut runtime, &mut slot, 1)[0].code,
        FaultCode::InvalidTransition
    );
    assert_eq!(runtime.state().package("t.p"), Some(&[][..]));

    // A panic inside the trusted host aborts and keeps unwinding, with the host kept.
    let terrain: RunFn = Box::new(|h: &mut dyn Host| ignore(h.terrain(&[])));
    let (mut runtime, mut slot) = probe(Probe {
        run: terrain,
        plan: Vec::new(),
    });
    slot.as_mut().unwrap().panic_on_terrain = true;
    let aborts = slot.as_ref().unwrap().aborts;
    assert!(catch_unwind(AssertUnwindSafe(|| step(&mut runtime, &mut slot, 1))).is_err());
    assert_eq!(
        slot.as_ref().expect("host kept").aborts,
        aborts + 2,
        "plan and the run"
    );
    assert_eq!(runtime.state().system("t.p:x"), Some(SystemStatus::Enabled));

    // A missing host is refused before any rule runs.
    let pass = runtime.plan(&mut slot, 2).expect("occupied slot");
    let planned = runtime.commit_plan(pass);
    let mut empty = HostSlot::<StoreHost>::empty();
    assert_eq!(
        runtime.plan(&mut empty, 2).unwrap_err().code,
        FaultCode::Protocol
    );
    assert_eq!(
        runtime.run(&mut empty, planned).unwrap_err().code,
        FaultCode::Protocol
    );
    assert_eq!(runtime.state().system("t.p:x"), Some(SystemStatus::Enabled));
}
