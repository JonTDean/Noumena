//! Canonical ABI edges. A top-level argument or return pointer Wasmtime cannot use (out of
//! bounds or misaligned) is a guest Trap raised before the host sees the call; a nested value the
//! host cannot lift is Malformed. A failing `cabi_realloc` faults with its own cause, whether
//! Wasmtime is lowering export arguments or an import's results. Fault codes keep the values
//! guests return and saves persist.
use super::meta;
use crate::fixtures::{
    BUMP_REALLOC, CORE_STUB_ENTRYPOINTS, TestHost, core_server_wat, core_server_wat_realloc,
    packages::run_code as native_code,
};
use noumena_mod_host::runtime::{CompiledMod, HostSlot, SandboxEngine, fault_from_status};
use noumena_mod_sdk::{
    Bounds, ComponentId, Coord, EntityId, FaultCode, Host, HostError, Membership, SpatialQuery,
    abi::{Command, MAX_COMMANDS},
};

const IMPORTS: &str = r#"
    (import "noumena:api/server@0.1.0" "get-context" (func $ctx (param i32)))
    (import "noumena:api/server@0.1.0" "definitions" (func $defs (param i32 i32 i32)))
    (import "noumena:api/server@0.1.0" "submit" (func $sub (param i32 i32 i32)))"#;

fn run_code(wasm: &[u8]) -> FaultCode {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let compiled = CompiledMod::compile(&engine, wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let err = compiled
        .invoke_run(&mut slot, meta(), b"x")
        .expect_err("invocation must fault");
    assert!(slot.is_occupied());
    err.code
}

fn run_body(body: &str) -> Vec<u8> {
    core_server_wat(
        IMPORTS,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              {body}
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
    )
}

#[test]
fn unusable_top_level_pointers_trap_and_unliftable_nested_values_are_malformed() {
    for (name, body, code) in [
        (
            "out-of-bounds list",
            "(call $sub (i32.const 0xffff0000) (i32.const 8) (i32.const 2048))",
            FaultCode::Trap,
        ),
        (
            "misaligned list",
            "(call $defs (i32.const 1025) (i32.const 1) (i32.const 2048))",
            FaultCode::Trap,
        ),
        (
            "misaligned return pointer",
            "(call $ctx (i32.const 1028))",
            FaultCode::Trap,
        ),
        (
            "out-of-bounds nested string",
            "(i32.store8 (i32.const 1024) (i32.const 0))
             (i32.store (i32.const 1028) (i32.const 0xffff0000))
             (i32.store (i32.const 1032) (i32.const 16))
             (call $defs (i32.const 1024) (i32.const 1) (i32.const 2048))",
            FaultCode::Malformed,
        ),
    ] {
        assert_eq!(run_code(&run_body(body)), code, "{name}");
    }
}

const FAILURES: [(&str, &str, FaultCode); 4] = [
    ("trap", "unreachable", FaultCode::Trap),
    ("loop", "(loop $l (br $l)) (i32.const 0)", FaultCode::Fuel),
    ("out-of-bounds result", "(i32.const -16)", FaultCode::Trap),
    (
        "refused growth",
        "(if (i32.eq (memory.grow (i32.const 2000)) (i32.const -1)) (then unreachable))
         (i32.const 0)",
        FaultCode::Memory,
    ),
];

#[test]
fn realloc_failures_while_lowering_export_arguments() {
    for (name, realloc, code) in FAILURES {
        let wasm = core_server_wat_realloc(
            realloc,
            "",
            &format!(
                "{CORE_STUB_ENTRYPOINTS}
                (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
                  (call $pub_state (i32.const 0) (i32.const 0)))"
            ),
        );
        assert_eq!(run_code(&wasm), code, "{name}");
    }
}

#[test]
fn realloc_failures_while_lowering_import_results() {
    for (name, failure, code) in FAILURES {
        let realloc = format!("(if (global.get $armed) (then {failure} (return))) {BUMP_REALLOC}");
        let wasm = core_server_wat_realloc(
            &realloc,
            IMPORTS,
            &format!(
                "{CORE_STUB_ENTRYPOINTS}
                (global $armed (mut i32) (i32.const 0))
                (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
                  (i32.store8 (i32.const 1024) (i32.const 1))
                  (i32.store (i32.const 1028) (i32.const 0))
                  (global.set $armed (i32.const 1))
                  (call $defs (i32.const 1024) (i32.const 1) (i32.const 2048))
                  (global.set $armed (i32.const 0))
                  (call $pub_state (i32.const 0) (i32.const 0)))"
            ),
        );
        assert_eq!(run_code(&wasm), code, "{name}");
    }
}

#[test]
fn fault_codes_keep_their_guest_and_persisted_values() {
    use FaultCode::*;
    let codes = [
        Malformed,
        InvalidId,
        Limit,
        Unavailable,
        ReadOnly,
        InvalidTransition,
        Footprint,
        Protocol,
        Trap,
        Fuel,
        Memory,
        Watchdog,
        Incompatible,
    ];
    for (value, code) in (1..).zip(codes) {
        assert_eq!(code as u32, value, "{code:?}");
        assert_eq!(fault_from_status(value), Some(code));
    }
    assert_eq!(fault_from_status(0), None);
}

/// A native rule meets what decoding a guest's frame enforces, in the same order: a zero entity
/// faults `InvalidId` before the transaction's own checks, and a spatial request's cursor is
/// checked right after its limit, before the next request's.
#[test]
fn native_requests_fault_as_decoded_guest_frames_do() {
    let origin = Coord { x: 0, y: 0, z: 0 };
    let full = vec![
        Command::Terrain {
            position: origin,
            tile: 0
        };
        MAX_COMMANDS
    ];
    let zero = Command::Despawn {
        entity: EntityId::START,
    };
    let submit = move |h: &mut dyn Host| {
        h.submit(&full)?;
        // The transaction's command cap would refuse this frame, were it checked first.
        h.submit(&[zero]).map(|_| Vec::new())
    };
    assert_eq!(native_code(submit), Some(FaultCode::InvalidId));
    let query = move |after, limit| SpatialQuery {
        component: ComponentId(0),
        bounds: Bounds {
            min: origin,
            max: origin,
        },
        center: origin,
        radius: 0,
        membership: Membership::All,
        after,
        limit,
    };
    let requests = [query(Some(EntityId::START), 1), query(None, 0)];
    let spatial = move |h: &mut dyn Host| h.spatial(&requests).map(|_| Vec::new());
    assert_eq!(native_code(spatial), Some(FaultCode::InvalidId));
}

#[test]
fn a_native_rule_cannot_report_an_engine_only_fault() {
    for code in [FaultCode::Fuel, FaultCode::Memory, FaultCode::Watchdog] {
        let claim = move |_: &mut dyn Host| Err(HostError::new(code, "claimed"));
        assert_eq!(native_code(claim), Some(FaultCode::Protocol), "{code:?}");
    }
    let own = |_: &mut dyn Host| Err(HostError::new(FaultCode::InvalidId, "its own"));
    assert_eq!(native_code(own), Some(FaultCode::InvalidId));
}
