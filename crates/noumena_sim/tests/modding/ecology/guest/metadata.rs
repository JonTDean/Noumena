use super::{ecology_app, install, roots, wat};
use crate::ticks;
use noumena_mod_host::package::PackageSet;
use noumena_mod_sdk::{
    ComponentId,
    abi::{Command, encode_commands},
};
use noumena_sim::{
    ModRuntime,
    ecology::{EcologyConfig, EcologyState},
};

#[test]
fn a_guest_can_read_the_worlds_configured_capacities_and_allocator() {
    let mut app = ecology_app();
    let before = app.world().resource::<EcologyState>().last_id();
    {
        let mut config = app.world_mut().resource_mut::<EcologyConfig>();
        config.plants_per_chunk = 619;
        config.animals_per_chunk = 73;
    }
    let dir = tempfile::tempdir().unwrap();
    let set = PackageSet::load(&roots(dir.path(), None)).unwrap();
    let component = ComponentId(set.registry().id("t.m:note").unwrap());
    let spawn = encode_commands(&[Command::Spawn {
        component,
        payload: b"n",
    }])
    .unwrap();
    let data = spawn
        .iter()
        .map(|byte| format!("\\{byte:02x}"))
        .collect::<String>();
    // Canonical result<world-metadata, host-error>: aligned record payload starts at 8.
    let imports = r#"(import "noumena:api/server@0.1.0" "get-world-metadata"
        (func $metadata (param i32)))
        (import "noumena:api/server@0.1.0" "submit" (func $submit (param i32 i32 i32)))"#;
    let run = format!(
        r#"(data (i32.const 4096) "{data}") (func (export "run-system") (param i32 i32 i32 i32) (result i32)
        (if (local.get 3) (then (return (call $pub_state (local.get 2) (local.get 3)))))
        (call $submit (i32.const 4096) (i32.const {}) (i32.const 2112))
        (if (i32.load8_u (i32.const 2112)) (then unreachable))
        (call $metadata (i32.const 2048))
        (if (i32.load8_u (i32.const 2048)) (then unreachable))
        (call $pub_state (i32.const 2056) (i32.const 16)))"#,
        spawn.len()
    );
    install(&mut app, wat::server_component(imports, &run));
    ticks(&mut app, 1);
    let runtime = app.world().resource::<ModRuntime>();
    let mut expected = Vec::new();
    let count = runtime.packages().registry().names().count() as u32;
    expected.extend(count.to_le_bytes());
    expected.extend(619u16.to_le_bytes());
    expected.extend(73u16.to_le_bytes());
    expected.extend((before + 1).to_le_bytes());
    assert_eq!(runtime.state().package("t.m"), Some(expected.as_slice()));
}
