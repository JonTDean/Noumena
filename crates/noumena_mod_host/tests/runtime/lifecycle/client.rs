use crate::fixtures::{TestHost, core_client_wat, core_server_wat};
use noumena_mod_host::runtime::{CompiledClientMod, CompiledMod, HostSlot, SandboxEngine};
use noumena_mod_sdk::{
    Chunk, ComponentId, Coord, EntityId, FaultCode, SpeciesId,
    abi::{Command, encode_commands},
    schema::{Draw, InputEvent, Instance, encode_draws, encode_footprint},
};

#[test]
fn supports_initialize_plan_migrate_and_isolated_client_present() {
    let engine = SandboxEngine::new().expect("sandbox engine");
    let mut slot = HostSlot::new(TestHost::with_population(2));

    let valid_plan = encode_footprint(&[Chunk { x: -1, y: 0, z: 2 }]).expect("encode footprint");
    let valid_draws = encode_draws(&[Draw {
        entity: EntityId::new(5).unwrap(),
        position: Coord { x: 1, y: 2, z: 3 },
        appearance: 7,
        rgba: 0xFF00_AAFF,
        frame: 1,
    }])
    .expect("encode draws");

    let plan_bytes_str: String = valid_plan.iter().map(|b| format!("\\{b:02x}")).collect();
    let full_mod = core_server_wat(
        r#"(import "noumena:api/server@0.1.0" "submit-migration" (func $mig (param i32 i32 i32)))"#,
        &format!(
            "(data (i32.const 0) \"{plan_bytes_str}\")
             (data (i32.const 64) \"init-ok\")
             (func (export \"initialize\") (result i32)
               (call $pub_state (i32.const 64) (i32.const 7)))
             (func (export \"plan\") (param i32 i32 i32 i32) (result i32)
               (call $pub_plan (i32.const 0) (i32.const {})))
             (func (export \"run-system\") (param i32 i32) (param $sptr i32) (param $slen i32) (result i32)
               (call $pub_state (local.get $sptr) (local.get $slen)))
             (func (export \"migrate-state\") (param i32 i32) (param $sptr i32) (param $slen i32) (result i32)
               (call $mig (local.get $sptr) (local.get $slen) (i32.const 2048))
               (call $pub_state (i32.const 64) (i32.const 4)))",
            valid_plan.len()
        ),
    );
    let compiled = CompiledMod::compile(&engine, &full_mod).expect("compile full mod");
    assert_eq!(
        compiled
            .invoke_initialize(&mut slot, "demo:mod", 0)
            .unwrap(),
        b"init-ok"
    );
    assert_eq!(
        compiled
            .invoke_plan(&mut slot, "demo:mod", "tick_sys", 1, b"init-ok")
            .unwrap(),
        vec![Chunk { x: -1, y: 0, z: 2 }]
    );
    let mig_cmds = encode_commands(&[Command::Remove {
        entity: EntityId::new(1).unwrap(),
        component: ComponentId(0),
    }])
    .unwrap();
    assert_eq!(
        compiled
            .invoke_migrate(&mut slot, "demo:mod", 1, 1, 2, &mig_cmds)
            .unwrap(),
        b"init"
    );
    assert_eq!(slot.as_ref().unwrap().staged_migrations, 1);

    let draw_str: String = valid_draws.iter().map(|b| format!("\\{b:02x}")).collect();
    let client_wat = core_client_wat(
        "",
        &format!(
            "(data (i32.const 0) \"{draw_str}\")
             (func (export \"present\") (param i64 i32 i32 i32 i32) (result i32)
               (call $pub_draws (i32.const 0) (i32.const {})))",
            valid_draws.len()
        ),
    );
    let client_mod = CompiledClientMod::compile(&engine, &client_wat).expect("compile client mod");
    let draws = client_mod
        .invoke_present(
            "demo:client",
            "present",
            7,
            &[Instance {
                entity: EntityId::new(5).unwrap(),
                species: SpeciesId(0),
                appearance: 7,
                position: Coord { x: 1, y: 2, z: 3 },
                state: vec![1],
            }],
            &[InputEvent {
                kind: 1,
                value: 2,
                position: None,
            }],
        )
        .expect("client present");
    assert_eq!(draws.len(), 1);
    assert_eq!(draws[0].rgba, 0xFF00_AAFF);

    let bad_client = CompiledClientMod::compile(&engine, &full_mod);
    assert_eq!(
        bad_client.err().map(|e| e.code),
        Some(FaultCode::Incompatible)
    );
}
