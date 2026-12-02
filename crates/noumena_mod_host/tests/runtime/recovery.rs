//! Every way an invocation can end returns the borrowed host to its slot unchanged. Population
//! allocation is compared by pointer; `host_alloc` bounds what an invocation copies.
use super::fixtures::{
    CORE_STUB_ENTRYPOINTS, STUB_ENTRYPOINTS, TestHost, core_server_wat, server_wat,
};
use noumena_mod_host::runtime::{
    CompiledMod, HostSlot, InvocationMeta, SandboxEngine, StoreOptions,
};
use noumena_mod_sdk::FaultCode;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn meta() -> InvocationMeta<'static> {
    InvocationMeta {
        package: "demo:mod",
        system: "tick_sys",
        tick: 7,
    }
}

/// A server guest whose `run` export has `body`, optionally adding core instances before the
/// guest and a `cleanup` post-return function.
fn guest(engine: &SandboxEngine, extra: &str, body: &str, cleanup: Option<&str>) -> CompiledMod {
    let cleanup_fn = cleanup
        .map(|c| format!("(func (export \"cleanup\") (param i32) {c})"))
        .unwrap_or_default();
    let wasm = server_wat(
        "",
        extra,
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS} {cleanup_fn}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32) {body})"
        ),
        cleanup.map(|_| "cleanup"),
    );
    CompiledMod::compile(engine, &wasm).expect("compile guest")
}

#[test]
fn recovers_host_slot_after_every_kind_of_failure() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let publish = "(call $pub_state (i32.const 0) (i32.const 0))";
    let ok_mod = guest(&engine, "", publish, None);
    let host = TestHost::with_population(32);
    let orig_ptr = host.population.as_ptr();
    let mut slot = HostSlot::new(host);

    let setup = ok_mod.clone().with_options(StoreOptions {
        fail_setup: true,
        ..StoreOptions::default()
    });
    let five_memories =
        "(core module $extra (memory 1) (memory 1) (memory 1) (memory 1) (memory 1))
                         (core instance $x (instantiate $extra))";
    let malformed_import = CompiledMod::compile(
        &engine,
        &core_server_wat(
            r#"(import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#,
            &format!(
                "{CORE_STUB_ENTRYPOINTS}
                (data (i32.const 64) \"bad-cmd\")
                (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
                  (call $sub (i32.const 64) (i32.const 7) (i32.const 2048))
                  (drop (call $pub_state (i32.const 0) (i32.const 0)))
                  (i32.const 0))"
            ),
        ),
    )
    .expect("compile malformed import guest");
    let cases = [
        ("store setup", setup, FaultCode::Memory),
        (
            "instantiation",
            guest(&engine, five_memories, publish, None),
            FaultCode::Limit,
        ),
        (
            "fuel",
            guest(&engine, "", "(loop $l (br $l)) (i32.const 0)", None),
            FaultCode::Fuel,
        ),
        ("malformed import", malformed_import, FaultCode::Malformed),
        (
            "guest trap",
            guest(&engine, "", "unreachable", None),
            FaultCode::Trap,
        ),
        (
            "post-return",
            guest(&engine, "", publish, Some("unreachable")),
            FaultCode::Trap,
        ),
    ];
    for (name, failing, code) in cases {
        let err = failing.invoke_run(&mut slot, meta(), &[]).expect_err(name);
        assert_eq!(err.code, code, "{name}");
        assert!(slot.is_occupied(), "{name}");
        assert_eq!(
            slot.as_ref().unwrap().population.as_ptr(),
            orig_ptr,
            "{name}"
        );
        ok_mod
            .invoke_run(&mut slot, meta(), &[])
            .unwrap_or_else(|err| panic!("healthy run after {name}: {err}"));
    }

    let panic_mod = CompiledMod::compile(
        &engine,
        &core_server_wat(
            r#"(import "noumena:api/server@0.1.0" "get-context" (func $ctx (param i32)))"#,
            &format!(
                "{CORE_STUB_ENTRYPOINTS}
                (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
                  (call $ctx (i32.const 1024))
                  (call $pub_state (i32.const 0) (i32.const 0)))"
            ),
        ),
    )
    .expect("compile panic mod");
    slot.as_mut().unwrap().panic_on_context = true;
    let unwound = catch_unwind(AssertUnwindSafe(|| {
        let _ = panic_mod.invoke_run(&mut slot, meta(), &[]);
    }));
    assert!(unwound.is_err());
    assert!(slot.is_occupied());
    assert_eq!(slot.as_ref().unwrap().population.as_ptr(), orig_ptr);
    slot.as_mut().unwrap().panic_on_context = false;
    assert!(ok_mod.invoke_run(&mut slot, meta(), &[]).is_ok());
}
