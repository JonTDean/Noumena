use super::*;
use noumena_sim::world::modding::session::reload_code;

fn code(step: u8, migration: &str) -> Vec<u8> {
    let body = format!(
        r#"
        (data (i32.const 0) "NF01\00\00\00\00")
        (func (export "initialize") (result i32)
            (call $pub_state (i32.const 100) (i32.const 1)))
        (func (export "plan") (param i32 i32 i32 i32) (result i32)
            (call $pub_plan (i32.const 0) (i32.const 8)))
        (func (export "run-system") (param i32 i32) (param $state i32) (param i32) (result i32)
            (i32.store8 (i32.const 100) (i32.add (i32.load8_u (local.get $state)) (i32.const {step})))
            (call $pub_state (i32.const 100) (i32.const 1)))
        (func (export "migrate-state") (param i32 i32) (param $state i32) (param i32) (result i32)
            {migration}
            (call $pub_state (local.get $state) (i32.const 1)))"#
    );
    wat::core_server_wat("", &body)
}

#[test]
fn reload_code_is_atomic_at_the_completed_tick() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    extra(root, "", true);
    let read = || base_packages(&[root.into()]).unwrap();
    fs::write(root.join("rules.wasm"), code(1, "")).unwrap();
    let mut live = Server::new(&config());
    load_world_with_packages(live.app.world_mut(), &frozen(root), read()).unwrap();
    let w = live.app.world_mut();
    assert!(run_tick(w));
    let state = |w: &bevy_ecs::world::World| {
        w.resource::<ModRuntime>()
            .state()
            .package("aaa.extra")
            .unwrap()[0]
    };
    assert_eq!(state(w), 1);
    let before = world_state_hash(w);
    if !cfg!(debug_assertions) {
        assert!(reload_code(w, read()).unwrap_err().contains("development"));
        assert_eq!(world_state_hash(w), before);
        return;
    }
    for bytes in [b"bad code".to_vec(), code(2, "unreachable")] {
        fs::write(root.join("rules.wasm"), bytes).unwrap();
        assert!(reload_code(w, read()).is_err());
        assert_eq!(state(w), 1);
        assert_eq!(world_state_hash(w), before);
    }
    fs::write(root.join("rules.wasm"), code(3, "")).unwrap();
    let manifest = fs::read_to_string(root.join("package.toml")).unwrap();
    for (file, contents) in [
        (
            "data.toml",
            "[[definitions]]\nid='aaa.extra:added'\nkind='event'".into(),
        ),
        (
            "package.toml",
            manifest.replace("'noumena.base'='*'", "'noumena.base'='>=0'"),
        ),
        (
            "package.toml",
            manifest.replace("phase='lifecycle'", "phase='animals'"),
        ),
        ("package.toml", format!("state_schema=2\n{manifest}")),
    ] {
        fs::write(root.join(file), contents).unwrap();
        assert!(reload_code(w, read()).is_err());
        assert_eq!(world_state_hash(w), before);
        fs::write(root.join("data.toml"), "").unwrap();
        fs::write(root.join("package.toml"), &manifest).unwrap();
    }
    reload_code(w, read()).unwrap();
    assert_eq!(state(w), 1);
    assert_ne!(world_state_hash(w), before);
    assert!(run_tick(w));
    assert_eq!(state(w), 4);
    let path = root.join("reloaded.save");
    save_world(w, &path, IVec3::ZERO).unwrap();
    let expected = world_state_hash(w);
    load_world_with_packages(w, &path, read()).unwrap();
    assert_eq!(world_state_hash(w), expected);
}
