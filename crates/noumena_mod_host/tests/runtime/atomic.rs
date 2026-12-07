//! Guest invocations commit atomically through the scheduler: nothing staged by a failed call
//! reaches the store, instances never outlive a call, and committed state hashes repeat.
use crate::fixtures::{
    CORE_STUB_ENTRYPOINTS, STUB_ENTRYPOINTS, core_server_wat,
    packages::{Pkg, load, system},
    server_wat, step,
    store::StoreHost,
};
use noumena_mod_host::runtime::{HostSlot, Runtime, SandboxEngine, SystemStatus};
use noumena_mod_sdk::{
    ComponentId, FaultCode,
    abi::{Command, encode_commands},
};
use std::collections::BTreeMap;

const NOTE: &str = "[[definitions]]
id = 't.ok:note'
kind = 'component'
schema = { kind = 'opaque', version = 1, max_bytes = 64 }";
const SUBMIT: &str =
    r#"(import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#;

/// A guest whose run-system submits one spawn of `t.ok:note`, then runs `after`.
fn spawner(component: u32, after: &str) -> Vec<u8> {
    let frame = encode_commands(&[Command::Spawn {
        component: ComponentId(component),
        payload: &[7; 8],
    }])
    .expect("command frame");
    let escaped: String = frame.iter().map(|b| format!("\\{b:02x}")).collect();
    core_server_wat(
        SUBMIT,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (data (i32.const 8192) \"{escaped}\")
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (call $sub (i32.const 8192) (i32.const {}) (i32.const 2048))
              {after}
              (call $pub_state (i32.const 0) (i32.const 0)))",
            frame.len()
        ),
    )
}

/// `t.ok` and `t.bad` each run one guest system; `t.bad`'s guest is `bad`.
fn scenario(bad: impl Fn(u32) -> Vec<u8>) -> (Runtime<StoreHost>, HostSlot<StoreHost>) {
    let data_only = load(&[Pkg {
        data: NOTE,
        ..Pkg::new("t.ok", "")
    }]);
    let note = data_only
        .registry()
        .id("t.ok:note")
        .expect("note component");
    let (ok, bad) = (spawner(note, ""), bad(note));
    let (ok_sys, bad_sys) = (
        system("t.ok:spawn", "plants", ""),
        system("t.bad:run", "plants", ""),
    );
    let set = load(&[
        Pkg {
            data: NOTE,
            server: Some(&ok),
            ..Pkg::new("t.ok", &ok_sys)
        },
        Pkg {
            server: Some(&bad),
            ..Pkg::new("t.bad", &bad_sys)
        },
    ]);
    let engine = SandboxEngine::new().expect("sandbox engine");
    let mut runtime = Runtime::from_package_set(&engine, &set, BTreeMap::new()).expect("runtime");
    let mut slot = HostSlot::new(StoreHost::new(set, 1));
    assert!(
        runtime
            .initialize(&mut slot, 1)
            .expect("occupied slot")
            .is_empty()
    );
    (runtime, slot)
}

#[test]
fn a_trap_after_a_staged_spawn_commits_nothing() {
    let (mut runtime, mut slot) = scenario(|note| spawner(note, "unreachable"));
    let faults = step(&mut runtime, &mut slot, 1);
    assert_eq!(faults.len(), 1);
    let disabled = SystemStatus::Disabled {
        code: FaultCode::Trap,
        tick: 1,
    };
    assert_eq!(runtime.state().system("t.bad:run"), Some(disabled));
    assert_eq!(
        runtime.state().system("t.ok:spawn"),
        Some(SystemStatus::Enabled)
    );
    // `t.bad` ran first and staged entity 1; only `t.ok`'s spawn was committed, as entity 1.
    let host = slot.as_ref().unwrap();
    assert_eq!(
        (host.store.live_entity_count(), host.store.last_entity_id()),
        (1, 1)
    );
}

#[test]
fn a_cleanup_trap_discards_the_published_state() {
    let cleanup_traps = |_| {
        let body = format!(
            "{STUB_ENTRYPOINTS}
            (data (i32.const 64) \"\\09\")
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (call $pub_state (i32.const 64) (i32.const 1)))
            (func (export \"cleanup\") (param i32) unreachable)"
        );
        server_wat("", "", "", "", &body, Some("cleanup"))
    };
    let (mut runtime, mut slot) = scenario(cleanup_traps);
    let faults = step(&mut runtime, &mut slot, 1);
    assert_eq!(faults[0].code, FaultCode::Trap);
    assert_eq!(runtime.state().package("t.bad"), Some(&[][..]));
}

#[test]
fn guest_instances_carry_no_hidden_state_between_calls() {
    let counter = |_| {
        core_server_wat(
            "",
            &format!(
                "{CORE_STUB_ENTRYPOINTS}
                (global $calls (mut i32) (i32.const 0))
                (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
                  (global.set $calls (i32.add (global.get $calls) (i32.const 1)))
                  (i32.store8 (i32.const 64) (global.get $calls))
                  (call $pub_state (i32.const 64) (i32.const 1)))"
            ),
        )
    };
    let (mut runtime, mut slot) = scenario(counter);
    for tick in 1..=3 {
        assert!(step(&mut runtime, &mut slot, tick).is_empty());
        assert_eq!(
            runtime.state().package("t.bad"),
            Some(&[1][..]),
            "tick {tick}"
        );
    }
}

#[test]
fn repeated_runs_with_faults_hash_identically_without_invoking_rules() {
    let hashes = || {
        let (mut runtime, mut slot) = scenario(|note| spawner(note, "unreachable"));
        let initial = runtime.state().fingerprint();
        step(&mut runtime, &mut slot, 1);
        let store = slot.into_inner().expect("host").store.fingerprint();
        // The host is gone, so reading and hashing the state cannot invoke any rule.
        (initial, runtime.state().fingerprint(), store)
    };
    let (initial, first, store) = hashes();
    assert_ne!(
        initial, first,
        "the disabled status and new state are hashed"
    );
    assert_eq!(hashes(), (initial, first, store));
}
