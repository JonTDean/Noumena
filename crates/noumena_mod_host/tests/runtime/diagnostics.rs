//! Diagnostic text stays bounded whatever names a guest chooses, and guest-chosen text never
//! decides a fault code.
use crate::fixtures::{CORE_STUB_ENTRYPOINTS, TestHost, compile_wat, core_server_wat};
use crate::lifecycle::meta;
use noumena_mod_host::runtime::{CompiledMod, HostSlot, MAX_DIAGNOSTIC_BYTES, SandboxEngine};
use noumena_mod_sdk::FaultCode;

fn run_fault(engine: &SandboxEngine, body: &str) -> (FaultCode, usize) {
    let wasm = core_server_wat("", &format!("{CORE_STUB_ENTRYPOINTS} {body}"));
    let compiled = CompiledMod::compile(engine, &wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(1));
    let err = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("guest faults");
    (err.code, err.message.len())
}

#[test]
fn guest_chosen_names_cannot_inflate_diagnostics() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let long = "a".repeat(200_000);
    let (code, len) = run_fault(
        &engine,
        &format!(
            "(func ${long} unreachable)
             (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
               (call ${long}) (i32.const 0))"
        ),
    );
    assert_eq!(code, FaultCode::Trap);
    assert!(len <= MAX_DIAGNOSTIC_BYTES, "trap message of {len} bytes");

    // Wasmparser refuses names over 100,000 bytes as malformed; under that, admission names the
    // unsupported import, and its message is still capped.
    for (len, expected) in [
        (50_000, FaultCode::Incompatible),
        (200_000, FaultCode::Malformed),
    ] {
        let name = "b".repeat(len);
        let import = compile_wat(&format!("(component (import \"{name}\" (func)))"));
        let err = CompiledMod::compile(&engine, &import)
            .err()
            .expect("refused");
        assert_eq!(err.code, expected, "{len}-byte import name");
        assert!(err.message.len() <= MAX_DIAGNOSTIC_BYTES);
    }
}

#[test]
fn guest_function_names_cannot_choose_a_fault_code() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let (code, _) = run_fault(
        &engine,
        "(func $spoof (@name \"resource limit exceeded: memory count too high at 5\")
           (export \"run-system\") (param i32 i32 i32 i32) (result i32)
           unreachable)",
    );
    assert_eq!(code, FaultCode::Trap);
}
