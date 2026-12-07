//! Which phase may call which import. Plan only reads; initialize and run also use services and
//! submit commands; migrate reads and submits migrations. Anything else latches a fault before
//! the host does work.
use crate::fixtures::{TestHost, core_server_wat};
use crate::lifecycle::meta;
use noumena_mod_host::runtime::{CompiledMod, HostSlot, SandboxEngine, deterministic_random};
use noumena_mod_sdk::FaultCode::{self, Protocol, ReadOnly};

const IMPORTS: &str = r#"
  (import "noumena:api/server@0.1.0" "get-context" (func $ctx (param i32)))
  (import "noumena:api/server@0.1.0" "get-world" (func $world (param i32)))
  (import "noumena:api/server@0.1.0" "definitions" (func $defs (param i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "query-components"
    (func $qc (param i32 i64 i32 i32 i64 i32 i32 i32 i32 i32 i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "events" (func $events (param i64 i32 i32 i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "terrain" (func $terrain (param i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "spatial" (func $spatial (param i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "paths" (func $paths (param i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "random" (func $random (param i64 i64 i32)))
  (import "noumena:api/server@0.1.0" "submit" (func $submit (param i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "submit-migration" (func $migrate (param i32 i32 i32)))"#;

const OK: Option<FaultCode> = None;
const P: Option<FaultCode> = Some(Protocol);
const RO: Option<FaultCode> = Some(ReadOnly);

/// Each import's call and its outcome in initialize, plan, run and migrate.
const MATRIX: [(&str, [Option<FaultCode>; 4]); 11] = [
    ("(call $ctx (i32.const 2048))", [OK, OK, OK, OK]),
    ("(call $world (i32.const 2048))", [OK, OK, OK, OK]),
    (
        "(call $defs (i32.const 4096) (i32.const 0) (i32.const 2048))",
        [OK, OK, OK, OK],
    ),
    (
        "(call $qc (i32.const 0) (i64.const 0) (i32.const 1) (i32.const 0) (i64.const 0)
           (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0)
           (i32.const 0) (i32.const 2048))",
        [OK, OK, OK, OK],
    ),
    (
        "(call $events (i64.const 7) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 1) (i32.const 2048))",
        [OK, P, OK, P],
    ),
    (
        "(call $terrain (i32.const 4096) (i32.const 0) (i32.const 2048))",
        [OK, P, OK, P],
    ),
    (
        "(call $spatial (i32.const 4096) (i32.const 0) (i32.const 2048))",
        [OK, P, OK, P],
    ),
    (
        "(call $paths (i32.const 4096) (i32.const 0) (i32.const 2048))",
        [OK, P, OK, P],
    ),
    (
        "(call $random (i64.const 3) (i64.const 9) (i32.const 2048))",
        [OK, P, OK, P],
    ),
    (
        "(call $submit (i32.const 1024) (i32.const 8) (i32.const 2048))",
        [OK, RO, OK, P],
    ),
    (
        "(call $migrate (i32.const 1024) (i32.const 8) (i32.const 2048))",
        [P, RO, P, OK],
    ),
];

/// A guest whose every lifecycle export runs `call` and then publishes `output` (or its phase's
/// empty output).
fn guest(engine: &SandboxEngine, call: &str, output: &str) -> CompiledMod {
    let state = if output.is_empty() {
        "(call $pub_state (i32.const 0) (i32.const 0))"
    } else {
        output
    };
    let wasm = core_server_wat(
        IMPORTS,
        &format!(
            "(data (i32.const 0) \"NF01\\00\\00\\00\\00\")
             (data (i32.const 1024) \"NC01\\00\\00\\00\\00\")
             (func (export \"initialize\") (result i32) {call} {state})
             (func (export \"plan\") (param i32 i32 i32 i32) (result i32)
               {call} (call $pub_plan (i32.const 0) (i32.const 8)))
             (func (export \"run-system\") (param i32 i32 i32 i32) (result i32) {call} {state})
             (func (export \"migrate-state\") (param i32 i32 i32 i32) (result i32) {call} {state})"
        ),
    );
    CompiledMod::compile(engine, &wasm).expect("compile guest")
}

#[test]
fn each_phase_reaches_only_its_imports() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    for (call, outcomes) in MATRIX {
        let compiled = guest(&engine, call, "");
        let mut slot = HostSlot::new(TestHost::with_population(2));
        let results = [
            compiled
                .invoke_initialize(&mut slot, "demo:mod", 0)
                .map(drop),
            compiled
                .invoke_plan(&mut slot, "demo:mod", "tick_sys", 1, &[])
                .map(drop),
            compiled.invoke_run(&mut slot, meta(), &[]).map(drop),
            compiled
                .invoke_migrate(&mut slot, "demo:mod", 1, 1, 2, &[])
                .map(drop),
        ];
        let codes = results.map(|res| res.err().map(|err| err.code));
        assert_eq!(codes, outcomes, "{call}");
    }
}

#[test]
fn service_results_are_lowered_into_guest_memory() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    // result<u64, host-error>: discriminant at 2048, the value at 2056.
    let compiled = guest(
        &engine,
        "(call $random (i64.const 3) (i64.const 9) (i32.const 2048))",
        "(call $pub_state (i32.const 2056) (i32.const 8))",
    );
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let state = compiled.invoke_run(&mut slot, meta(), &[]).expect("run");
    let expected = deterministic_random(42, "demo:mod", "sys", 7, 3, 9);
    assert_eq!(state, expected.to_le_bytes());
}

#[test]
fn an_empty_host_slot_is_a_protocol_fault() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let compiled = guest(&engine, "", "");
    let mut slot = HostSlot::<TestHost>::empty();
    let err = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("no host");
    assert_eq!(err.code, Protocol);
    assert!(!slot.is_occupied());
}
