use super::success;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::FaultCode;
use noumena_server::{ServerConfig, build_configured_server_app};
use noumena_sim::{ModDiagnostics, ModRuntime, run_tick};
use std::fs;

#[test]
fn sdk_rust_panic_disables_only_its_system_in_the_server() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    success(root, &["new", "panic"]);
    let dir = root.join("panic");
    fs::write(dir.join("src/lib.rs"), include_str!("fixtures/panic.rs")).unwrap();
    fs::write(
        dir.join("package.toml"),
        r#"
id = "guard.rust"
version = "0.1.0"
api = { major = 0, minor = 1 }
server = "rule.wasm"
[[systems]]
id = "guard.rust:panic"
phase = "plants"
[[systems]]
id = "guard.rust:witness"
phase = "animals"
"#,
    )
    .unwrap();
    success(root, &["build", "panic"]);
    let mut app = build_configured_server_app(&ServerConfig {
        mod_paths: vec![dir],
        ..Default::default()
    })
    .unwrap();
    for tick in 1..=3 {
        assert!(run_tick(app.world_mut()));
        let state = app.world().resource::<ModRuntime>().state();
        assert_eq!(
            state.system("guard.rust:panic"),
            Some(SystemStatus::Disabled {
                code: FaultCode::Trap,
                tick: 1
            })
        );
        assert_eq!(
            state.system("guard.rust:witness"),
            Some(SystemStatus::Enabled)
        );
        assert_eq!(state.package("guard.rust"), Some(&[tick][..]));
        let faults = &app.world().resource::<ModDiagnostics>().0;
        assert_eq!(faults.len(), 1);
        assert_eq!(
            (
                &*faults[0].package,
                &*faults[0].system,
                faults[0].tick,
                faults[0].code
            ),
            ("guard.rust", "guard.rust:panic", 1, FaultCode::Trap)
        );
    }
}
