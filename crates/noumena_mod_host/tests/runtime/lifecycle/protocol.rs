//! Output publication and status rules: publication faults latch even when the guest ignores
//! them, publication is terminal, and only known statuses name their fault.
use super::meta;
use crate::fixtures::{
    CORE_STUB_ENTRYPOINTS, STUB_ENTRYPOINTS, TestHost, core_client_wat, core_server_wat, server_wat,
};
use noumena_mod_host::runtime::{CompiledClientMod, CompiledMod, HostSlot, SandboxEngine};
use noumena_mod_sdk::FaultCode;

const TWO_MIB_STATE: &str = "(drop (memory.grow (i32.const 40))) (drop (call $pub_state (i32.const 0) (i32.const 2097152)))";

/// A core server guest with the given `initialize`, `plan`, `run-system` and `migrate-state` bodies.
fn lifecycle(imports: &str, init: &str, plan: &str, run: &str, migrate: &str) -> CompiledMod {
    let wasm = core_server_wat(
        imports,
        &format!(
            "(func (export \"initialize\") (result i32) {init})
             (func (export \"plan\") (param i32 i32 i32 i32) (result i32) {plan})
             (func (export \"run-system\") (param i32 i32 i32 i32) (result i32) {run})
             (func (export \"migrate-state\") (param i32 i32 i32 i32) (result i32) {migrate})"
        ),
    );
    let engine = SandboxEngine::new().expect("sandbox engine");
    CompiledMod::compile(&engine, &wasm).expect("compile guest")
}

#[test]
fn ignored_publication_faults_fail_a_zero_status() {
    let ignored = format!("{TWO_MIB_STATE} (i32.const 0)");
    let short_footprint = "(i32.store (i32.const 0) (i32.const 0x3130464e))
        (i32.store (i32.const 4) (i32.const 1))
        (drop (call $pub_plan (i32.const 0) (i32.const 8))) (i32.const 0)";
    let compiled = lifecycle("", &ignored, short_footprint, &ignored, &ignored);
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let init = compiled.invoke_initialize(&mut slot, "demo:mod", 0);
    assert_eq!(init.expect_err("initialize").code, FaultCode::Limit);
    let plan = compiled.invoke_plan(&mut slot, "demo:mod", "tick_sys", 1, &[]);
    assert_eq!(plan.expect_err("plan").code, FaultCode::Malformed);
    let run = compiled.invoke_run(&mut slot, meta(), &[]);
    assert_eq!(run.expect_err("run").code, FaultCode::Limit);
    let migrate = compiled.invoke_migrate(&mut slot, "demo:mod", 1, 1, 2, &[]);
    assert_eq!(migrate.expect_err("migrate").code, FaultCode::Limit);
}

#[test]
fn impossible_frame_counts_are_limit_faults() {
    let huge = "(data (i32.const 0) \"NF01\\ff\\ff\\ff\\ff\")
        (func (export \"plan\") (param i32 i32 i32 i32) (result i32)
          (call $pub_plan (i32.const 0) (i32.const 8)))";
    let state = "(call $pub_state (i32.const 0) (i32.const 0))";
    let wasm = core_server_wat(
        "",
        &format!(
            "{huge}
            (func (export \"initialize\") (result i32) {state})
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32) {state})
            (func (export \"migrate-state\") (param i32 i32 i32 i32) (result i32) {state})"
        ),
    );
    let engine = SandboxEngine::new().expect("sandbox engine");
    let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let err = compiled
        .invoke_plan(&mut slot, "demo:mod", "tick_sys", 1, &[])
        .expect_err("u32::MAX chunks");
    assert_eq!(err.code, FaultCode::Limit);

    let client = core_client_wat(
        "",
        "(data (i32.const 0) \"ND01\\ff\\ff\\ff\\ff\")
         (func (export \"present\") (param i64 i32 i32 i32 i32) (result i32)
           (drop (call $pub_draws (i32.const 0) (i32.const 8))) (i32.const 0))",
    );
    let client = CompiledClientMod::compile(&engine, &client).expect("compile client");
    let err = client
        .invoke_present("demo:client", "present", 7, &[], &[])
        .expect_err("u32::MAX draws");
    assert_eq!(err.code, FaultCode::Limit);

    let short_draws = core_client_wat(
        "",
        "(data (i32.const 0) \"ND01\\01\\00\\00\\00\")
         (func (export \"present\") (param i64 i32 i32 i32 i32) (result i32)
           (drop (call $pub_draws (i32.const 0) (i32.const 8))) (i32.const 0))",
    );
    let client = CompiledClientMod::compile(&engine, &short_draws).expect("compile client");
    let err = client
        .invoke_present("demo:client", "present", 7, &[], &[])
        .expect_err("ignored malformed draws");
    assert_eq!(err.code, FaultCode::Malformed);
}

#[test]
fn publication_is_terminal_and_post_return_cannot_publish() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let after_publish = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "get-context" (func $ctx (param i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (drop (call $pub_state (i32.const 0) (i32.const 0)))
              (call $ctx (i32.const 1024))
              (i32.const 0))"
        ),
    );
    let only_post_return = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32) (i32.const 0))
            (func (export \"cleanup\") (param i32)
              (drop (call $pub_state (i32.const 0) (i32.const 0))))"
        ),
        Some("cleanup"),
    );
    let mut slot = HostSlot::new(TestHost::with_population(2));
    for wasm in [after_publish, only_post_return] {
        let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
        let err = compiled
            .invoke_run(&mut slot, meta(), &[])
            .expect_err("protocol fault");
        assert_eq!(err.code, FaultCode::Protocol);
    }
}

#[test]
fn guest_statuses_name_their_fault_and_unknown_or_engine_only_statuses_are_protocol() {
    let mut slot = HostSlot::new(TestHost::with_population(2));
    for (status, code) in [
        (1, FaultCode::Malformed),
        (3, FaultCode::Limit),
        // Only the engine observes these.
        (10, FaultCode::Protocol),
        (11, FaultCode::Protocol),
        (12, FaultCode::Protocol),
        (13, FaultCode::Incompatible),
        (14, FaultCode::Protocol),
        (99, FaultCode::Protocol),
        (-1, FaultCode::Protocol),
    ] {
        let run =
            format!("(drop (call $pub_state (i32.const 0) (i32.const 0))) (i32.const {status})");
        let compiled = lifecycle("", "(i32.const 0)", "(i32.const 0)", &run, "(i32.const 0)");
        let err = compiled
            .invoke_run(&mut slot, meta(), &[])
            .expect_err("nonzero status");
        assert_eq!(err.code, code, "status {status}");
    }
}
