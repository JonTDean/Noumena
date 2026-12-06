//! Mount the same faulty guests as the sandbox tests in a real freshly seeded server.
use super::wat;
#[path = "../../../../../../noumena_mod_host/tests/runtime/fixtures/faults/mod.rs"]
mod faults;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::FaultCode;
use noumena_server::{ServerConfig, build_configured_server_app, reload_packages, status};
use noumena_sim::{ModDiagnostics, ModRuntime, run_tick};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn add(root: &Path, name: &str, wasm: Vec<u8>) -> PathBuf {
    let project = root.join(name);
    fs::create_dir(&project).unwrap();
    let manifest = format!(
        "id='guard.{name}'\nversion='1.0.0'\napi={{major=0,minor=1}}\nserver='rule.wasm'\n[[systems]]\nid='guard.{name}:run'\nphase='lifecycle'"
    );
    fs::write(project.join("package.toml"), manifest).unwrap();
    fs::write(project.join("rule.wasm"), wasm).unwrap();
    project
}

fn oversized_read() -> Vec<u8> {
    let imports =
        r#"(import "noumena:api/server@0.1.0" "terrain" (func $terrain (param i32 i32 i32)))"#;
    let body = r#"(func (export "run-system") (param i32 i32 i32 i32) (result i32)
        (call $terrain (i32.const 0) (i32.const 4097) (i32.const 60000))
        (call $pub_state (i32.const 0) (i32.const 0)))"#;
    wat::core_server_wat(imports, &format!("{} {body}", wat::CORE_STUB_ENTRYPOINTS))
}

fn counter() -> Vec<u8> {
    let body = r#"(func (export "run-system") (param i32 i32) (param $state i32) (param $len i32) (result i32)
        (i32.store8 (i32.const 64) (i32.add (i32.const 1)
          (if (result i32) (local.get $len) (then (i32.load8_u (local.get $state))) (else (i32.const 0)))))
        (call $pub_state (i32.const 64) (i32.const 1)))"#;
    wat::core_server_wat("", &format!("{} {body}", wat::CORE_STUB_ENTRYPOINTS))
}

#[test]
fn package_faults_disable_only_their_system_and_rejected_imports_preserve_live_ticks() {
    let temp = tempfile::tempdir().unwrap();
    let expected = [
        ("fuel", FaultCode::Fuel, faults::looping()),
        ("memory", FaultCode::Memory, faults::memory_growth()),
        ("trap", FaultCode::Trap, faults::trap()),
        ("read", FaultCode::Limit, oversized_read()),
    ];
    let mut paths = Vec::new();
    for (name, _, wasm) in &expected {
        paths.push(add(temp.path(), name, wasm.clone()));
    }
    let healthy = add(temp.path(), "witness", counter());
    paths.push(healthy.clone());
    let config = ServerConfig {
        seed: 42,
        mod_paths: paths,
        ..Default::default()
    };
    let mut app = build_configured_server_app(&config).unwrap();
    for tick in 1..=3 {
        assert!(run_tick(app.world_mut()));
        let world = app.world();
        let state = world.resource::<ModRuntime>().state();
        let diagnostics = &world.resource::<ModDiagnostics>().0;
        assert_eq!(diagnostics.len(), expected.len(), "{diagnostics:?}");
        for (name, code, _) in &expected {
            let owner = format!("guard.{name}");
            let system = format!("{owner}:run");
            assert_eq!(
                state.system(&system),
                Some(SystemStatus::Disabled {
                    code: *code,
                    tick: 1
                })
            );
            assert_eq!(state.package(&owner), Some(&[][..]));
            assert!(diagnostics.iter().any(|d| d.package == owner
                && d.system == system
                && d.tick == 1
                && d.code == *code
                && !d.message.is_empty()));
        }
        assert_eq!(state.package("guard.witness"), Some(&[tick][..]));
    }

    let before = status(&mut app).unwrap();
    let forbidden =
        wat::compile_wat(r#"(component (import "wasi:cli/environment@0.2.0" (instance)))"#);
    fs::write(healthy.join("rule.wasm"), forbidden).unwrap();
    let error = build_configured_server_app(&config)
        .map(drop)
        .expect_err("forbidden import admitted");
    assert!(
        error.contains("wasi:cli/environment") && error.contains("Incompatible"),
        "{error}"
    );
    if cfg!(debug_assertions) {
        let error = reload_packages(app.world_mut(), None).unwrap_err();
        assert!(error.contains("wasi:cli/environment"), "{error}");
    }
    assert_eq!(status(&mut app).unwrap(), before);
    assert!(run_tick(app.world_mut()));
    assert_eq!(
        app.world()
            .resource::<ModRuntime>()
            .state()
            .package("guard.witness"),
        Some(&[4][..])
    );
}
