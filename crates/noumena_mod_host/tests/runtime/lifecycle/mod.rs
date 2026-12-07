mod abi;
mod client;
mod protocol;

use crate::fixtures::{
    CORE_STUB_ENTRYPOINTS, STUB_ENTRYPOINTS, TestHost, core_server_wat, server_wat,
};
use noumena_mod_host::runtime::{CompiledMod, HostSlot, InvocationMeta, SandboxEngine};
use noumena_mod_sdk::FaultCode;

pub(super) fn meta() -> InvocationMeta<'static> {
    InvocationMeta {
        package: "demo:mod",
        system: "tick_sys",
        tick: 7,
    }
}

#[test]
fn post_return_overwrite_preserves_copied_bytes_and_cleanup_failures_rollback() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let overwrite = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (data (i32.const 128) \"bounded-owned-output\")
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (local $rc i32)
              (local.set $rc (call $pub_state (i32.const 128) (i32.const 20)))
              (i32.store8 (i32.const 128) (i32.const 88))
              (local.get $rc))
            (func (export \"cleanup\") (param i32)
              (i32.store8 (i32.const 129) (i32.const 89)))"
        ),
        Some("cleanup"),
    );
    let mod_overwrite = CompiledMod::compile(&engine, &overwrite).expect("compile overwrite");
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let out = mod_overwrite
        .invoke_run(&mut slot, meta(), &[])
        .expect("post-return memory overwrite must not corrupt copied state");
    assert_eq!(out, b"bounded-owned-output");

    for (cleanup_body, expected) in [
        ("unreachable", FaultCode::Trap),
        ("(loop $l (br $l))", FaultCode::Fuel),
        (
            "(drop (call $pub_state (i32.const 0) (i32.const 0)))",
            FaultCode::Protocol,
        ),
    ] {
        let wasm = server_wat(
            "",
            "",
            "",
            "",
            &format!(
                "{STUB_ENTRYPOINTS}
                (data (i32.const 128) \"staged\")
                (func (export \"run\") (param i32 i32 i32 i32) (result i32)
                  (call $pub_state (i32.const 128) (i32.const 6)))
                (func (export \"cleanup\") (param i32) {cleanup_body})"
            ),
            Some("cleanup"),
        );
        let compiled = CompiledMod::compile(&engine, &wasm).expect("compile cleanup fault");
        let err = compiled
            .invoke_run(&mut slot, meta(), &[])
            .expect_err("cleanup fault must fail invocation");
        assert_eq!(err.code, expected);
    }
}

#[test]
fn enforces_phase_publications_and_instantiation_inactivity() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let missing = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32) (i32.const 0))"
        ),
        None,
    );
    let duplicate = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (drop (call $pub_state (i32.const 0) (i32.const 0)))
              (drop (call $pub_state (i32.const 0) (i32.const 0)))
              (i32.const 0))"
        ),
        None,
    );
    let wrong_kind = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (drop (call $pub_plan (i32.const 0) (i32.const 8)))
              (i32.const 0))"
        ),
        None,
    );
    let start_import = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func $on_start (drop (call $pub_state (i32.const 0) (i32.const 0))))
            (start $on_start)
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
        None,
    );

    let mut slot = HostSlot::new(TestHost::with_population(2));
    for bytes in [missing, duplicate, wrong_kind, start_import] {
        let compiled = CompiledMod::compile(&engine, &bytes).expect("compile protocol test");
        let err = compiled
            .invoke_run(&mut slot, meta(), &[])
            .expect_err("protocol violation");
        assert_eq!(err.code, FaultCode::Protocol);
    }
}

#[test]
fn latches_ignored_host_faults_while_allowing_unavailable_event_queries() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let events_mod = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "events" (func $ev (param i64 i32 i32 i32 i32 i32)))
           (import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (data (i32.const 64) \"bad-cmd\")
            (func (export \"run-system\") (param i32 i32) (param $sptr i32) (param $slen i32) (result i32)
              (if (i32.eq (local.get $slen) (i32.const 0))
                (then
                  (call $ev (i64.const 999) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 8) (i32.const 2048)))
                (else
                  (call $sub (i32.const 64) (i32.const 7) (i32.const 2048))))
              (drop (call $pub_state (i32.const 0) (i32.const 0)))
              (i32.const 0))"
        ),
    );
    let compiled = CompiledMod::compile(&engine, &events_mod).expect("compile events/submit mod");
    let mut slot = HostSlot::new(TestHost::with_population(2));

    compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect("ordinary Unavailable event query must not latch a fault");

    let err = compiled
        .invoke_run(&mut slot, meta(), b"x")
        .expect_err("malformed submit ignored by guest must remain latched");
    assert_eq!(err.code, FaultCode::Malformed);
}
