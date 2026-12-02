//! Native rules meet the guest's guarantees: the same request checks, call budget, latch and
//! output bounds; an ignored fault or a panic commits nothing; a host panic or a missing host is
//! an engine failure, never a mod fault.
use crate::{
    fixtures::{
        packages::{Probe, RunFn, ignore, probe, run_code},
        step,
        store::StoreHost,
    },
    schedule::{Ignored, Scripted, runtime},
};
use noumena_mod_host::runtime::{HostSlot, SystemStatus};
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, FaultCode, Host, Membership, PathRequest, SpatialQuery,
    abi::MAX_STATE_BYTES, guest::EventQuery,
};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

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
fn native_requests_meet_the_shared_checks_before_the_host() {
    // This host answers these services `Unavailable`, an ordinary outcome; only the shared
    // checks can turn them into faults.
    let origin = Coord { x: 0, y: 0, z: 0 };
    let bounds = Bounds {
        min: origin,
        max: origin,
    };
    let path = PathRequest {
        bounds,
        start: origin,
        goal: origin,
        max_nodes: 1,
        max_steps: 1,
    };
    let spatial = SpatialQuery {
        component: ComponentId(0),
        bounds,
        center: origin,
        radius: 0,
        membership: Membership::All,
        after: None,
        limit: 0,
    };
    let events = EventQuery {
        tick: 1,
        topic: None,
        after: 0,
        limit: 0,
    };
    let probes: [RunFn; 4] = [
        Box::new(move |h: &mut dyn Host| ignore(h.terrain(&[origin; 4097]))),
        Box::new(move |h: &mut dyn Host| ignore(h.paths(&[path; 65]))),
        Box::new(move |h: &mut dyn Host| ignore(h.spatial(&[spatial]))),
        Box::new(move |h: &mut dyn Host| ignore(h.events(events))),
    ];
    for (index, run) in probes.into_iter().enumerate() {
        assert_eq!(run_code(run), Some(FaultCode::Limit), "probe {index}");
    }
}

#[test]
fn native_call_budget_and_outputs_match_the_guest() {
    let calls = |count: usize| {
        move |h: &mut dyn Host| {
            (0..count).try_for_each(|_| h.context().map(drop))?;
            Ok(Vec::new())
        }
    };
    assert_eq!(
        run_code(calls(255)),
        None,
        "255 calls plus the output fit 256"
    );
    assert_eq!(run_code(calls(256)), Some(FaultCode::Limit));
    assert_eq!(
        run_code(|_| Ok(vec![0; MAX_STATE_BYTES + 1])),
        Some(FaultCode::Limit)
    );
    let unordered = vec![Chunk { x: 1, y: 0, z: 0 }, Chunk { x: 0, y: 0, z: 0 }];
    let (runtime, mut slot) = probe(Probe {
        run: Box::new(|_| Ok(Vec::new())),
        plan: unordered,
    });
    let pass = runtime.plan(&mut slot, 1).expect("occupied slot");
    assert_eq!(pass.faults()[0].code, FaultCode::Malformed);
}

#[test]
fn a_latched_fault_refuses_later_calls_and_outranks_a_panic() {
    let refused = Arc::new(AtomicBool::new(false));
    let seen = refused.clone();
    let code = run_code(move |h| {
        let _ = h.events(EventQuery {
            tick: 1,
            topic: None,
            after: 0,
            limit: 0,
        });
        seen.store(h.context().is_err(), Ordering::SeqCst);
        panic!("a rule unwrapping the refused call");
    });
    assert_eq!(
        code,
        Some(FaultCode::Limit),
        "the latched fault, as for a trapping guest"
    );
    assert!(refused.load(Ordering::SeqCst));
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
    let planned = runtime.commit_plan(pass).expect("a fresh plan");
    let mut empty = HostSlot::<StoreHost>::empty();
    let refused = runtime.initialize(&mut empty, 2).unwrap_err();
    assert_eq!(refused.code, FaultCode::Protocol);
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
