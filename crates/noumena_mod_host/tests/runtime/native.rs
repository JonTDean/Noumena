//! Native rules meet the guest's guarantees: the same request checks, call budget, latch and
//! output bounds; an ignored fault or a panic commits nothing.
use crate::{
    fixtures::{
        packages::{Probe, RunFn, ignore, probe, run_code},
        step,
    },
    schedule::{Ignored, Scripted, runtime},
};
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, FaultCode, Host, HostError, Membership, PathRequest,
    SpatialQuery, abi::MAX_STATE_BYTES, guest::EventQuery,
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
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
    let calls = |count: usize, fails: bool| {
        move |h: &mut dyn Host| {
            (0..count).try_for_each(|_| h.context().map(drop))?;
            match fails {
                true => Err(HostError::new(FaultCode::InvalidId, "scripted")),
                false => Ok(Vec::new()),
            }
        }
    };
    assert_eq!(
        run_code(calls(255, false)),
        None,
        "255 calls and the output fit 256"
    );
    assert_eq!(
        run_code(calls(256, false)),
        Some(FaultCode::Limit),
        "no call left to publish"
    );
    let own = Some(FaultCode::InvalidId);
    assert_eq!(
        run_code(calls(256, true)),
        own,
        "a failing rule publishes nothing"
    );
    assert_eq!(run_code(calls(257, true)), Some(FaultCode::Limit));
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
