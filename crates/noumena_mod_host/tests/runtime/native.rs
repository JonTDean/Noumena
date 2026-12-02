//! Native rules meet the guest's guarantees: an ignored host fault or a panic commits nothing
//! and leaves the host in place, while an unavailable read stays an ordinary outcome.
use crate::schedule::{Ignored, Scripted, runtime};
use noumena_mod_sdk::FaultCode;

#[test]
fn native_rules_cannot_commit_after_ignoring_a_host_error_or_panicking() {
    let ignoring = |ignored| Scripted {
        ignore: Some(ignored),
        ..Scripted::default()
    };
    for (rule, code) in [
        (ignoring(Ignored::Submit), FaultCode::InvalidId),
        (ignoring(Ignored::BadQuery), FaultCode::Limit),
        (
            Scripted {
                panic: true,
                ..Scripted::default()
            },
            FaultCode::Trap,
        ),
    ] {
        let (mut runtime, mut slot) = runtime(rule, Scripted::default());
        let before = runtime.state().package("t.a").unwrap().to_vec();
        let faults = runtime.run(&mut slot, 1);
        assert!(faults.iter().all(|f| f.code == code && f.package == "t.a"));
        assert_eq!(faults.len(), 2, "both active t.a systems fault");
        assert_eq!(runtime.state().package("t.a"), Some(&before[..]));
        let host = slot.as_ref().expect("the host is never lost");
        assert_eq!(host.store.live_entity_count(), 0);
        assert_eq!(host.aborts, 2);
    }
}

#[test]
fn an_unavailable_read_is_an_ordinary_outcome_for_native_rules() {
    let rule = Scripted {
        ignore: Some(Ignored::Unavailable),
        ..Scripted::default()
    };
    let (mut runtime, mut slot) = runtime(rule, Scripted::default());
    assert!(runtime.run(&mut slot, 1).is_empty());
    assert_eq!(runtime.state().package("t.a"), Some(&[0, 1, 2][..]));
}
