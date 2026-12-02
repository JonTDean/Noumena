//! Host-supplied inputs over their caps are refused before the guest runs; guest-supplied key
//! lists and queries that break their bounds are refused before they reach the host.
use super::meta;
use crate::fixtures::{CORE_STUB_ENTRYPOINTS, TestHost, core_client_wat, core_server_wat};
use noumena_mod_host::runtime::{CompiledClientMod, CompiledMod, HostSlot, SandboxEngine};
use noumena_mod_sdk::{
    Coord, EntityId, FaultCode, SpeciesId,
    abi::{MAX_RECORDS, MAX_STATE_BYTES},
    schema::Instance,
};

#[test]
fn oversized_package_state_is_refused_at_every_entry_point() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let wasm = core_server_wat(
        "",
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (call $pub_state (i32.const 0) (i32.const 0)))"
        ),
    );
    let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let state = vec![0; MAX_STATE_BYTES + 1];
    let plan = compiled.invoke_plan(&mut slot, "demo:mod", "tick_sys", 1, &state);
    assert_eq!(plan.expect_err("plan").code, FaultCode::Limit);
    let run = compiled.invoke_run(&mut slot, meta(), &state);
    assert_eq!(run.expect_err("run").code, FaultCode::Limit);
    let migrate = compiled.invoke_migrate(&mut slot, "demo:mod", 1, 1, 2, &state);
    assert_eq!(migrate.expect_err("migrate").code, FaultCode::Limit);
    let at_cap = vec![0; MAX_STATE_BYTES];
    compiled
        .invoke_run(&mut slot, meta(), &at_cap)
        .expect("exactly 1 MiB of state is accepted");
}

#[test]
fn oversized_present_inputs_are_refused() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let client = core_client_wat(
        "",
        "(data (i32.const 0) \"ND01\\00\\00\\00\\00\")
         (func (export \"present\") (param i64 i32 i32 i32 i32) (result i32)
           (call $pub_draws (i32.const 0) (i32.const 8)))",
    );
    let client = CompiledClientMod::compile(&engine, &client).expect("compile client");
    let instance = |state: usize| Instance {
        entity: EntityId::new(1).unwrap(),
        species: SpeciesId(0),
        appearance: 0,
        position: Coord { x: 0, y: 0, z: 0 },
        state: vec![0; state],
    };
    let too_many = vec![instance(0); MAX_RECORDS + 1];
    let err = client
        .invoke_present("demo:client", "present", 7, &too_many, &[])
        .expect_err("instance count");
    assert_eq!(err.code, FaultCode::Limit);
    // An instance occupies 40 bytes of guest memory plus its state; the inputs share one
    // call's 4 MiB allowance with the 8-byte tick.
    let at_cap = vec![instance(983); MAX_RECORDS];
    client
        .invoke_present("demo:client", "present", 7, &at_cap, &[])
        .expect("8 + 4096 * (40 + 983) bytes fit");
    let over_cap = vec![instance(984); MAX_RECORDS];
    let err = client
        .invoke_present("demo:client", "present", 7, &over_cap, &[])
        .expect_err("8 + 4096 * (40 + 984) bytes exceed 4 MiB");
    assert_eq!(err.code, FaultCode::Limit);
}

#[test]
fn definition_key_lists_over_the_record_cap_are_refused() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let wasm = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "definitions" (func $defs (param i32 i32 i32)))"#,
        &format!(
            "{CORE_STUB_ENTRYPOINTS}
            (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
              (call $defs (i32.const 4096) (i32.const {}) (i32.const 2048))
              (call $pub_state (i32.const 0) (i32.const 0)))",
            MAX_RECORDS + 1
        ),
    );
    let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
    let mut slot = HostSlot::new(TestHost::with_population(2));
    let err = compiled
        .invoke_run(&mut slot, meta(), &[])
        .expect_err("4097 keys");
    assert_eq!(err.code, FaultCode::Limit);
    assert_eq!(slot.as_ref().unwrap().reads.get(), 0);
}

#[test]
fn invalid_queries_are_refused_before_reaching_the_host() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    // query-components(component, after, limit, due?, bounds?) flattened, then the return pointer.
    for (limit, bounds, code) in [
        (0, 0, FaultCode::Limit),
        (4097, 0, FaultCode::Limit),
        (1, 1, FaultCode::Malformed),
    ] {
        let wasm = core_server_wat(
            r#"(import "noumena:api/server@0.1.0" "query-components"
                 (func $qc (param i32 i64 i32 i32 i64 i32 i32 i32 i32 i32 i32 i32 i32)))"#,
            &format!(
                "{CORE_STUB_ENTRYPOINTS}
                (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
                  (call $qc (i32.const 0) (i64.const 0) (i32.const {limit}) (i32.const 0)
                    (i64.const 0) (i32.const {bounds}) (i32.const 0) (i32.const 0) (i32.const 0)
                    (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 2048))
                  (call $pub_state (i32.const 0) (i32.const 0)))"
            ),
        );
        let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
        let mut slot = HostSlot::new(TestHost::with_population(2));
        let err = compiled
            .invoke_run(&mut slot, meta(), &[])
            .expect_err("invalid query");
        assert_eq!(err.code, code, "limit {limit}, bounds {bounds}");
        assert_eq!(slot.as_ref().unwrap().reads.get(), 0);
    }
}

#[test]
fn spatial_requests_share_one_record_cap_before_reaching_the_host() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    // Two 72-byte spatial-query records at 4096; each `limit` field is at offset 64.
    for (first, second, refused) in [
        (2048, 2048, false),
        (4096, 1, true),
        (4096, 4096, true),
        (0, 1, true),
    ] {
        let wasm = core_server_wat(
            r#"(import "noumena:api/server@0.1.0" "spatial" (func $sp (param i32 i32 i32)))"#,
            &format!(
                "{CORE_STUB_ENTRYPOINTS}
                (func (export \"run-system\") (param i32 i32 i32 i32) (result i32)
                  (i32.store (i32.const 4160) (i32.const {first}))
                  (i32.store (i32.const 4232) (i32.const {second}))
                  (call $sp (i32.const 4096) (i32.const 2) (i32.const 2048))
                  (call $pub_state (i32.const 0) (i32.const 0)))"
            ),
        );
        let compiled = CompiledMod::compile(&engine, &wasm).expect("compile guest");
        let mut slot = HostSlot::new(TestHost::with_population(2));
        let res = compiled.invoke_run(&mut slot, meta(), &[]);
        let reads = slot.as_ref().unwrap().reads.get();
        if refused {
            assert_eq!(res.expect_err("over the call cap").code, FaultCode::Limit);
            assert_eq!(reads, 0, "{first} + {second} reached the host");
        } else {
            res.expect("4096 records in total fit");
            assert_eq!(reads, 1);
        }
    }
}
