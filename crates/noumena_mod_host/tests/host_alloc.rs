//! Host heap allocation bounds for guest transfers. The counter is process-wide, so every test
//! holds `serial()` and measures only its own invocation.
#[allow(dead_code)]
#[path = "runtime/fixtures/mod.rs"]
mod fixtures;

use fixtures::{CORE_STUB_ENTRYPOINTS, StringEncoding, TestHost, core_server_wat_encoded};
use noumena_mod_host::runtime::{CompiledMod, Diagnostic, HostSlot, InvocationMeta, SandboxEngine};
use noumena_mod_sdk::FaultCode;
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::{
    alloc::System,
    sync::{Mutex, MutexGuard},
};

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;
static SERIAL: Mutex<()> = Mutex::new(());
const MIB: isize = 1 << 20;
const SUBMIT: &str =
    r#"(import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#;
const DEFS: &str =
    r#"(import "noumena:api/server@0.1.0" "definitions" (func $defs (param i32 i32 i32)))"#;

fn serial() -> MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Heap bytes requested while `f` runs; `stats_alloc` already adds reallocation growth.
fn allocated<R>(f: impl FnOnce() -> R) -> (R, isize) {
    let region = Region::new(GLOBAL);
    let out = f();
    (out, region.change().bytes_allocated as isize)
}

fn meta() -> InvocationMeta<'static> {
    InvocationMeta {
        package: "demo:mod",
        system: "tick_sys",
        tick: 7,
    }
}

fn run_guest(wasm: &[u8]) -> (Result<Vec<u8>, Diagnostic>, isize) {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let compiled = CompiledMod::compile(&engine, wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(2));
    allocated(|| compiled.invoke_run(&mut slot, meta(), &[]))
}

fn run_fault(wasm: &[u8]) -> (FaultCode, isize) {
    let (res, bytes) = run_guest(wasm);
    (res.expect_err("invocation must fault").code, bytes)
}

/// A server guest with `imports`, module-level `extra` items and a `run-system` export running
/// `body` with one `$n` local.
fn run_system(imports: &str, extra: &str, body: &str) -> Vec<u8> {
    run_system_encoded(StringEncoding::UTF8, imports, extra, body)
}

fn run_system_encoded(encoding: StringEncoding, imports: &str, extra: &str, body: &str) -> Vec<u8> {
    let entry = "(func (export \"run-system\") (param i32 i32 i32 i32) (result i32) (local $n i32)";
    core_server_wat_encoded(
        encoding,
        imports,
        &format!("{CORE_STUB_ENTRYPOINTS} {extra} {entry} {body})"),
    )
}

/// 255 `definitions` calls, each naming one 3 MiB string that expands when transcoded to UTF-8.
fn transcoding_guest(encoding: StringEncoding, fill: u8, len: u32) -> Vec<u8> {
    let body = format!(
        "(drop (memory.grow (i32.const 63)))
        (memory.fill (i32.const 0x100000) (i32.const {fill}) (i32.const 3145728))
        (i32.store8 (i32.const 1024) (i32.const 0))
        (i32.store (i32.const 1028) (i32.const 0x100000))
        (i32.store (i32.const 1032) (i32.const {len}))
        (loop $again
          (call $defs (i32.const 1024) (i32.const 1) (i32.const 2048))
          (local.set $n (i32.add (local.get $n) (i32.const 1)))
          (br_if $again (i32.lt_u (local.get $n) (i32.const 255))))
        (call $pub_state (i32.const 0) (i32.const 0))"
    );
    run_system_encoded(encoding, DEFS, "", &body)
}

#[test]
fn transcoded_definition_names_are_bounded_before_allocation() {
    let _serial = serial();
    for (encoding, fill, len) in [
        // U+0808: three UTF-8 bytes per two guest bytes.
        (StringEncoding::UTF16, 0x08, 1_572_864),
        // Latin-1 0x80: two UTF-8 bytes per guest byte.
        (StringEncoding::CompactUTF16, 0x80, 3_145_728),
    ] {
        let (code, bytes) = run_fault(&transcoding_guest(encoding, fill, len));
        assert_eq!(code, FaultCode::Limit, "{encoding:?}");
        assert!(
            bytes < 16 * MIB,
            "{encoding:?}: ignored limit faults let the guest allocate {bytes} host bytes"
        );
    }
}

/// Four 3.5 MiB submissions leave about 2 MiB of the invocation's 16 MiB; `definitions` then
/// names `len` bytes of guest memory.
fn nearly_spent_guest(len: u32) -> Vec<u8> {
    let body = format!(
        "(drop (memory.grow (i32.const 64)))
        (loop $again
          (call $sub (i32.const 8192) (i32.const 3670033) (i32.const 2048))
          (local.set $n (i32.add (local.get $n) (i32.const 1)))
          (br_if $again (i32.lt_u (local.get $n) (i32.const 4))))
        (i32.store8 (i32.const 1024) (i32.const 0))
        (i32.store (i32.const 1028) (i32.const 0x10000))
        (i32.store (i32.const 1032) (i32.const {len}))
        (call $defs (i32.const 1024) (i32.const 1) (i32.const 2048))
        (call $pub_state (i32.const 0) (i32.const 0))"
    );
    let frame = r#"(data (i32.const 8192) "NC01\01\00\00\00\06\00\00\00\00\00\00\38\00")"#;
    run_system(&format!("{SUBMIT} {DEFS}"), frame, &body)
}

#[test]
fn nearly_spent_invocations_lift_no_more_than_remains() {
    let _serial = serial();
    let (small, small_bytes) = run_guest(&nearly_spent_guest(16));
    small.expect("a short name fits what remains");
    let (large, large_bytes) = run_guest(&nearly_spent_guest(4_000_000));
    assert_eq!(
        large.expect_err("over the remainder").code,
        FaultCode::Limit
    );
    assert!(
        large_bytes - small_bytes < MIB,
        "a name over the invocation's remainder was copied: {small_bytes} vs {large_bytes} bytes"
    );
}

#[test]
fn latched_faults_refuse_publication_before_copy() {
    let _serial = serial();
    let wasm = run_system(
        SUBMIT,
        r#"(data (i32.const 64) "bad-cmd")"#,
        "(drop (memory.grow (i32.const 16)))
        (call $sub (i32.const 64) (i32.const 7) (i32.const 2048))
        (call $pub_state (i32.const 0) (i32.const 1048576))",
    );
    let (code, bytes) = run_fault(&wasm);
    assert_eq!(code, FaultCode::Malformed);
    assert!(
        bytes < MIB / 2,
        "a 1 MiB state was copied after a fault: {bytes} bytes"
    );
}

#[test]
fn oversized_state_publication_is_refused_before_copy() {
    let _serial = serial();
    let wasm = run_system(
        "",
        "",
        "(drop (memory.grow (i32.const 40))) (call $pub_state (i32.const 0) (i32.const 2097152))",
    );
    let (code, bytes) = run_fault(&wasm);
    assert_eq!(code, FaultCode::Limit);
    assert!(bytes < MIB, "a 2 MiB state was copied: {bytes} bytes");
}

#[test]
fn impossible_command_counts_are_refused_before_allocation() {
    let _serial = serial();
    let wasm = run_system(
        SUBMIT,
        r#"(data (i32.const 8192) "NC01\ff\ff\ff\ff")"#,
        "(call $sub (i32.const 8192) (i32.const 8) (i32.const 2048))
        (call $pub_state (i32.const 0) (i32.const 0))",
    );
    let (code, bytes) = run_fault(&wasm);
    assert_eq!(code, FaultCode::Limit);
    assert!(bytes < MIB, "a u32::MAX count preallocated {bytes} bytes");
}

#[test]
fn noop_invocation_allocations_do_not_scale_with_population() {
    let _serial = serial();
    let engine = SandboxEngine::new().expect("sandbox engine");
    let noop = run_system("", "", "(call $pub_state (i32.const 0) (i32.const 0))");
    let compiled = CompiledMod::compile(&engine, &noop).expect("compile noop");
    let cost = |population: usize| {
        let mut slot = HostSlot::new(TestHost::with_population(population));
        compiled
            .invoke_run(&mut slot, meta(), &[])
            .expect("warm up");
        let ptr = slot.as_ref().expect("host").population.as_ptr();
        let (res, bytes) = allocated(|| compiled.invoke_run(&mut slot, meta(), &[]));
        res.expect("noop run");
        assert_eq!(slot.as_ref().expect("host").population.as_ptr(), ptr);
        bytes
    };
    let small = cost(10);
    let large = cost(200_000);
    assert!(large < MIB, "a 50 MiB population cost {large} host bytes");
    assert!((large - small).abs() < 64 << 10, "{small} vs {large} bytes");
}
