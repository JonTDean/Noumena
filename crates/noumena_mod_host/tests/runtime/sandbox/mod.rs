mod admission;
mod guards;
mod inputs;
mod limits;

use crate::fixtures::{STUB_ENTRYPOINTS, TestHost, compile_wat, server_wat};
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
fn infinite_loop_traps_with_deterministic_fuel_and_watchdog_is_distinct() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let loop_wasm = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (loop $inf (br $inf))
              (i32.const 0))"
        ),
        None,
    );
    let compiled = CompiledMod::compile(&engine, &loop_wasm).expect("compile loop mod");
    let mut slot = HostSlot::new(TestHost::with_population(4));

    let first = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("fuel fault");
    let second = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("deterministic repeat fuel fault");
    assert_eq!(first.code, FaultCode::Fuel);
    assert_eq!(second.code, FaultCode::Fuel);

    let engine = SandboxEngine::with_epoch_period(std::time::Duration::from_millis(10)).unwrap();
    let compiled = CompiledMod::compile(&engine, &loop_wasm).unwrap();
    drop(engine);
    let watchdog = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("watchdog fault");
    assert_eq!(watchdog.code, FaultCode::Watchdog);
}

#[test]
fn last_owner_wakes_the_watchdog_before_joining() {
    let engine = SandboxEngine::with_epoch_period(std::time::Duration::from_secs(30)).unwrap();
    let clone = engine.clone();
    drop(engine);
    let start = std::time::Instant::now();
    drop(clone);
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
}

#[test]
fn rejects_single_and_multi_memory_growth_above_64_mib() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let single_mem = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (if (i32.eq (memory.grow (i32.const 1025)) (i32.const -1))
                (then unreachable))
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
        None,
    );
    let compiled_single = CompiledMod::compile(&engine, &single_mem).expect("compile single mem");
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let err = compiled_single
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("single-memory >64MiB");
    assert_eq!(err.code, FaultCode::Memory);
    assert!(!err.is_engine_failure(), "the guest's own cap");

    let multi_mem = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (memory $extra 1)
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (if (i32.eq (memory.grow (i32.const 513)) (i32.const -1))
                (then unreachable))
              (if (i32.eq (memory.grow $extra (i32.const 513)) (i32.const -1))
                (then unreachable))
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
        None,
    );
    let compiled_multi = CompiledMod::compile(&engine, &multi_mem).expect("compile multi mem");
    let err = compiled_multi
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("aggregate multi-memory >64MiB");
    assert_eq!(err.code, FaultCode::Memory);
    assert!(!err.is_engine_failure(), "the guest's own cap");
}

#[test]
fn panic_trap_leaves_second_mod_running_and_rejects_forbidden_imports() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let trap_wasm = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32) unreachable)"
        ),
        None,
    );
    let ok_wasm = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (data (i32.const 64) \"ok\")
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (call $pub_state (i32.const 64) (i32.const 2)))"
        ),
        None,
    );
    let trap_mod = CompiledMod::compile(&engine, &trap_wasm).expect("compile trap mod");
    let ok_mod = CompiledMod::compile(&engine, &ok_wasm).expect("compile ok mod");
    let mut slot = HostSlot::new(TestHost::with_population(4));

    let err = trap_mod
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("unreachable trap");
    assert_eq!(err.code, FaultCode::Trap);

    let state = ok_mod
        .invoke_run(&mut slot, meta(), &[])
        .expect("healthy mod runs after sibling trap");
    assert_eq!(state, b"ok");

    for forbidden in [
        r#"(component (import "wasi:cli/environment@0.2.0" (instance)))"#,
        r#"(component (import "wasi:clocks/wall-clock@0.2.0" (instance)))"#,
        r#"(component (import "wasi:random/random@0.2.0" (instance)))"#,
        r#"(component (import "noumena:api/server@0.1.0" (instance (export "secret" (func)))))"#,
    ] {
        let bytes = compile_wat(forbidden);
        let err = match CompiledMod::compile(&engine, &bytes) {
            Ok(_) => panic!("forbidden import should be rejected: {forbidden}"),
            Err(err) => err,
        };
        assert_eq!(err.code, FaultCode::Incompatible);
    }
}
