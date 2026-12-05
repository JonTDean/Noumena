//! Candidate admission and fault classification at the edges of the sandbox limits.
use super::meta;
use crate::fixtures::{
    CORE_STUB_ENTRYPOINTS, STUB_ENTRYPOINTS, TestHost, compile_wat, core_client_wat,
    core_server_wat, server_wat,
};
use noumena_mod_host::runtime::{CompiledClientMod, CompiledMod, HostSlot, SandboxEngine};
use noumena_mod_sdk::FaultCode;

/// Rewrites an interface name in an encoded component; both names must have equal length.
fn renamed(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let (from, to) = (from.as_bytes(), to.as_bytes());
    let mut out = bytes.to_vec();
    let mut found = false;
    for at in 0..=out.len() - from.len() {
        if &out[at..at + from.len()] == from {
            out[at..at + from.len()].copy_from_slice(to);
            found = true;
        }
    }
    assert!(found, "interface name present");
    out
}

fn run_fault(extra_lowerings: &str, run_body: &str) -> FaultCode {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let wasm = server_wat(
        "",
        extra_lowerings,
        "",
        "",
        &format!(
            "{STUB_ENTRYPOINTS}
            (func (export \"run\") (param i32 i32 i32 i32) (result i32) {run_body})"
        ),
        None,
    );
    let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(1));
    let err = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("invocation must fault");
    assert!(slot.is_occupied());
    err.code
}

#[test]
fn rejects_imports_of_other_api_versions() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let server = core_server_wat(
        "",
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
    );
    CompiledMod::compile(&engine, &server).expect("the exact version compiles");
    for version in ["0.1.1", "0.1.9"] {
        let bumped = renamed(
            &server,
            "noumena:api/server@0.1.0",
            &format!("noumena:api/server@{version}"),
        );
        let err = CompiledMod::compile(&engine, &bumped)
            .err()
            .expect("refused");
        assert_eq!(err.code, FaultCode::Incompatible, "server@{version}");
    }

    let client = core_client_wat(
        "",
        "(data (i32.const 0) \"ND01\\00\\00\\00\\00\")
         (func (export \"present\") (param i64 i32 i32 i32 i32) (result i32)
           (call $pub_draws (i32.const 0) (i32.const 8)))",
    );
    CompiledClientMod::compile(&engine, &client).expect("the exact version compiles");
    let bumped = renamed(
        &client,
        "noumena:api/client@0.1.0",
        "noumena:api/client@0.1.1",
    );
    let err = CompiledClientMod::compile(&engine, &bumped)
        .err()
        .expect("refused");
    assert_eq!(err.code, FaultCode::Incompatible);
}

#[test]
fn rejects_a_present_export_with_wrong_parameter_types() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let wrong = compile_wat(
        r#"(component
          (core module $m (func (export "present") (param i32 i32 i32) (result i32) (i32.const 0)))
          (core instance $i (instantiate $m))
          (func (export "present") (param "a" u32) (param "b" u32) (param "c" u32) (result u32)
            (canon lift (core func $i "present"))))"#,
    );
    let err = CompiledClientMod::compile(&engine, &wrong)
        .err()
        .expect("refused");
    assert_eq!(err.code, FaultCode::Incompatible);
}

/// Growth past a module's own declared maximum is refused like growth past the sandbox cap, and
/// so is growth past what a 32-bit memory can address: each the guest's deterministic `Memory`
/// fault, never the engine's, whether the limiter or Wasmtime refuses it.
#[test]
fn classifies_growth_past_a_declared_maximum_or_a_memorys_type_as_memory() {
    let bounded = "(core module $bounded
          (memory 1 1)
          (table 1 1 funcref)
          (func (export \"grow-memory\") (result i32) (memory.grow (i32.const 1)))
          (func (export \"grow-table\") (result i32) (table.grow (ref.null func) (i32.const 1))))
        (core instance $b (instantiate $bounded))
        (alias core export $b \"grow-memory\" (core func $b_mem))
        (alias core export $b \"grow-table\" (core func $b_tab))
        (core module $wide
          (memory 1)
          (func (export \"grow-wide\") (result i32) (memory.grow (i32.const 65536))))
        (core instance $w (instantiate $wide))
        (alias core export $w \"grow-wide\" (core func $w_mem))";
    let engine = SandboxEngine::new().expect("sandbox engine");
    for grow in ["$grow_memory", "$grow_table", "$grow_wide"] {
        let wasm = server_wat(
            "",
            bounded,
            r#"(export "grow-memory" (func $b_mem)) (export "grow-table" (func $b_tab))
               (export "grow-wide" (func $w_mem))"#,
            r#"(import "host" "grow-memory" (func $grow_memory (result i32)))
               (import "host" "grow-table" (func $grow_table (result i32)))
               (import "host" "grow-wide" (func $grow_wide (result i32)))"#,
            &format!(
                "{STUB_ENTRYPOINTS}
                (func (export \"run\") (param i32 i32 i32 i32) (result i32)
                  (if (i32.eq (call {grow}) (i32.const -1)) (then unreachable))
                  (i32.const 0))"
            ),
            None,
        );
        let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
        let mut slot = HostSlot::new(TestHost::with_population(1));
        let err = compiled
            .invoke_run(&mut slot, meta(), &[])
            .expect_err("refused growth");
        assert_eq!(err.code, FaultCode::Memory, "{grow}");
        assert!(!err.is_engine_failure(), "{grow}");
    }
}

#[test]
fn reports_the_first_latched_fault_over_a_later_memory_failure() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let wasm = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (data (i32.const 64) \"bad-cmd\")
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (drop (memory.grow (i32.const 2000)))
              (call $sub (i32.const 64) (i32.const 7) (i32.const 2048))
              unreachable)"
        ),
    );
    let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(1));
    let err = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("latched submit fault");
    assert_eq!(err.code, FaultCode::Malformed);
}

#[test]
fn store_count_and_size_limits_fault_at_instantiation() {
    let ok = "(call $pub_state (i32.const 0) (i32.const 0))";
    let five_memories =
        "(core module $extra (memory 1) (memory 1) (memory 1) (memory 1) (memory 1))
                         (core instance $x (instantiate $extra))";
    assert_eq!(run_fault(five_memories, ok), FaultCode::Limit);
    let nine_tables = "(core module $extra (table 1 funcref) (table 1 funcref) (table 1 funcref)
                         (table 1 funcref) (table 1 funcref) (table 1 funcref) (table 1 funcref)
                         (table 1 funcref) (table 1 funcref))
                       (core instance $x (instantiate $extra))";
    assert_eq!(run_fault(nine_tables, ok), FaultCode::Limit);
    let instances: String = (0..20)
        .map(|n| format!("(core instance $x{n} (instantiate $extra))"))
        .collect();
    let many = format!("(core module $extra) {instances}");
    assert_eq!(run_fault(&many, ok), FaultCode::Limit);
    let huge_memory = "(core module $extra (memory 1025)) (core instance $x (instantiate $extra))";
    assert_eq!(run_fault(huge_memory, ok), FaultCode::Memory);
    let huge_table = "(core module $extra (table 65537 funcref))
                      (core instance $x (instantiate $extra))";
    assert_eq!(run_fault(huge_table, ok), FaultCode::Memory);
}
