use super::meta;
use crate::fixtures::{
    CORE_STUB_ENTRYPOINTS, STUB_ENTRYPOINTS, TestHost, compile_wat, core_server_wat, server_wat,
};
use noumena_mod_host::runtime::{CompiledMod, HostSlot, SandboxEngine};
use noumena_mod_sdk::FaultCode;

#[test]
fn enforces_call_count_and_cumulative_transfer_limits() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let spam_calls = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "get-context" (func $ctx (param i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (local $n i32)
              (loop $again
                (call $ctx (i32.const 1024))
                (local.set $n (i32.add (local.get $n) (i32.const 1)))
                (br_if $again (i32.lt_u (local.get $n) (i32.const 257))))
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
    );
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let compiled_spam = CompiledMod::compile(&engine, &spam_calls).expect("compile spam");
    assert_eq!(
        compiled_spam
            .invoke_run(&mut slot, meta(), &[])
            .expect_err(">256 calls")
            .code,
        FaultCode::Limit
    );

    let cumulative = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (data (i32.const 8192) \"NC01\\01\\00\\00\\00\\06\\00\\00\\00\\00\\00\\00\\38\\00\")
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (local $n i32)
              (drop (memory.grow (i32.const 64)))
              (loop $again
                (call $sub (i32.const 8192) (i32.const 3670033) (i32.const 2048))
                (local.set $n (i32.add (local.get $n) (i32.const 1)))
                (br_if $again (i32.lt_u (local.get $n) (i32.const 5))))
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
    );
    let compiled_cum = CompiledMod::compile(&engine, &cumulative).expect("compile cumulative");
    assert_eq!(
        compiled_cum
            .invoke_run(&mut slot, meta(), &[])
            .expect_err("5 * 3.5 MiB > 16 MiB invocation limit")
            .code,
        FaultCode::Limit
    );
}

#[test]
fn canonicalizes_nans_and_rejects_threads_and_relaxed_simd() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let nan_wasm = server_wat(
        "",
        "",
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32)
              (f64.store (i32.const 256) (f64.div (f64.const 0) (f64.const 0)))
              (f64.store (i32.const 264)
                (f64.add (f64.reinterpret_i64 (i64.const 0x7ff8000000000123)) (f64.const 1)))
              (call $pub_state (i32.const 256) (i32.const 16)))"
        ),
        None,
    );
    let mut slot = HostSlot::new(TestHost::with_population(1));
    let compiled_nan = CompiledMod::compile(&engine, &nan_wasm).expect("compile nan");
    let bytes = compiled_nan
        .invoke_run(&mut slot, meta(), &[])
        .expect("nan run");
    let a = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
    let b = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    assert_eq!(a & 0x7fff_ffff_ffff_ffff, 0x7ff8_0000_0000_0000);
    assert_eq!(b & 0x7fff_ffff_ffff_ffff, 0x7ff8_0000_0000_0000);

    for proposal in [
        r#"(component (core module (memory 1 2 shared)))"#,
        r#"(component (core module (func (result v128) (i32x4.relaxed_trunc_f32x4_s (v128.const i32x4 0 0 0 0)))))"#,
    ] {
        let raw = compile_wat(proposal);
        let err = match CompiledMod::compile(&engine, &raw) {
            Ok(_) => panic!("disabled proposal must be rejected: {proposal}"),
            Err(err) => err,
        };
        assert_eq!(err.code, FaultCode::Incompatible);
    }
}

#[test]
fn lift_fuel_exhaustion_is_a_limit_fault() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    // 65 keys name the same 1 MiB string: 65 MiB of guest bytes to lift in one call.
    let wasm = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "definitions" (func $defs (param i32 i32 i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (local $i i32)
              (local $key i32)
              (drop (memory.grow (i32.const 33)))
              (memory.fill (i32.const 0x100000) (i32.const 0x61) (i32.const 0x100000))
              (loop $k
                (local.set $key (i32.add (i32.const 0x200000) (i32.mul (local.get $i) (i32.const 12))))
                (i32.store8 (local.get $key) (i32.const 0))
                (i32.store offset=4 (local.get $key) (i32.const 0x100000))
                (i32.store offset=8 (local.get $key) (i32.const 0x100000))
                (local.set $i (i32.add (local.get $i) (i32.const 1)))
                (br_if $k (i32.lt_u (local.get $i) (i32.const 65))))
              (call $defs (i32.const 0x200000) (i32.const 65) (i32.const 2048))
              (drop (call $pub_state (i32.const 0) (i32.const 0)))
              (i32.const 0))"
        ),
    );
    let compiled = CompiledMod::compile(&engine, &wasm).expect("compile definitions mod");
    let mut slot = HostSlot::new(TestHost::with_population(1));
    let err = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("65 MiB of key names exceeds the call budget");
    assert_eq!(err.code, FaultCode::Limit);
}

#[test]
fn refuses_imports_after_a_latched_fault() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let wasm = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "get-context" (func $ctx (param i32)))
           (import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (data (i32.const 64) \"bad-cmd\")
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (local $n i32)
              (call $sub (i32.const 64) (i32.const 7) (i32.const 2048))
              (loop $again
                (call $ctx (i32.const 1024))
                (local.set $n (i32.add (local.get $n) (i32.const 1)))
                (br_if $again (i32.lt_u (local.get $n) (i32.const 10))))
              (drop (call $pub_state (i32.const 0) (i32.const 0)))
              (i32.const 0))"
        ),
    );
    let compiled = CompiledMod::compile(&engine, &wasm).expect("compile latch mod");
    let mut slot = HostSlot::new(TestHost::with_population(1));
    let err = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("latched malformed submit");
    assert_eq!(
        err.code,
        FaultCode::Malformed,
        "the first fault is reported"
    );
    assert_eq!(
        slot.as_ref().expect("host").reads.get(),
        0,
        "no read after the fault"
    );
}
