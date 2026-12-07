use super::*;
use noumena_mod_sdk::{
    ComponentId, EntityId,
    abi::{Command, encode_commands},
};
use noumena_sim::ModStorage;

#[test]
fn exact_base_refresh_cannot_write_records_even_when_it_returns_identical_state() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("base");
    let original = base_packages(&[]).unwrap();
    for (name, data) in original.package("noumena.base").unwrap().files() {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, data).unwrap();
    }
    let data = format!(
        "{ECOLOGY}\n[[definitions]]\nid='noumena.base:note'\nkind='component'\nschema={{kind='opaque',version=1,max_bytes=8}}"
    );
    fs::write(root.join("data/ecology.toml"), data).unwrap();
    let load = || PackageSet::load(std::slice::from_ref(&root)).unwrap();
    let note = ComponentId(load().registry().id("noumena.base:note").unwrap());
    let entity = EntityId::new(9).unwrap();
    let bytes = |cmd: Command<'_>| {
        let b = encode_commands(&[cmd]).unwrap();
        (
            b.len(),
            b.iter().map(|n| format!("\\{n:02x}")).collect::<String>(),
        )
    };
    let (spawn_len, spawn) = bytes(Command::Spawn {
        component: note,
        payload: b"before",
    });
    let (put_len, put) = bytes(Command::Put {
        entity,
        component: note,
        payload: b"changed",
    });
    let imports = r#"
(import "noumena:api/server@0.1.0" "submit" (func $submit (param i32 i32 i32)))
(import "noumena:api/server@0.1.0" "submit-migration" (func $migration (param i32 i32 i32)))"#;
    let body = format!(
        r#"
(data (i32.const 0) "NF01\00\00\00\00")
(data (i32.const 128) "{spawn}")
(data (i32.const 512) "{put}")
(func $check (if (i32.load8_u (i32.const 2048)) (then unreachable)))
(func (export "initialize") (result i32)
  (call $submit (i32.const 128) (i32.const {spawn_len}) (i32.const 2048)) (call $check)
  (call $pub_state (i32.const 0) (i32.const 1)))
(func (export "plan") (param i32 i32 i32 i32) (result i32) (call $pub_plan (i32.const 0) (i32.const 8)))
(func (export "run-system") (param i32 i32 i32 i32) (result i32) (call $pub_state (i32.const 0) (i32.const 1)))
(func (export "migrate-state") (param i32 i32) (param $s i32) (param $n i32) (result i32)
  (call $migration (i32.const 512) (i32.const {put_len}) (i32.const 2048)) (call $check)
  (call $pub_state (local.get $s) (local.get $n)))"#
    );
    fs::write(
        root.join("rules.wasm"),
        wat::core_server_wat(imports, &body),
    )
    .unwrap();
    let path = root.join("package.toml");
    let m = fs::read_to_string(&path)
        .unwrap()
        .replace("data =", "server='rules.wasm'\ndata =");
    fs::write(path, m).unwrap();
    let mut live = Server::new(&config());
    let view = load_world_with_packages(live.app.world_mut(), &frozen(dir.path()), load()).unwrap();
    let path = dir.path().join("v3");
    save_world(live.app.world_mut(), &path, view).unwrap();
    let before = world_state_hash(live.app.world_mut());
    load_world_with_packages(live.app.world_mut(), &path, load()).unwrap();
    assert_eq!(
        live.app
            .world()
            .resource::<ModStorage>()
            .components
            .get(note, entity),
        Some(b"before".as_slice())
    );
    assert_eq!(world_state_hash(live.app.world_mut()), before);
}
