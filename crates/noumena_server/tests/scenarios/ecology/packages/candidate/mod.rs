use super::*;
use std::fs;

const ECOLOGY: &str = include_str!("../../../../../../../content/base/data/ecology.toml");

fn extra(dir: &Path, data: &str, code: bool) -> PackageSet {
    let mut manifest = String::from(
        "id='aaa.extra'\nversion='1.0.0'\napi={major=0,minor=1}\ndata=['data.toml']\ndependencies={'noumena.base'='*'}\n",
    );
    if code {
        manifest.push_str(
            "server='rules.wasm'\n[[systems]]\nid='aaa.extra:check'\nphase='lifecycle'\n",
        );
        let run = r#"(func (export "run-system") (param i32 i32 i32 i32) (result i32)
            (call $pub_state (i32.const 0) (i32.const 0)))"#;
        let body = format!("{} {run}", wat::CORE_STUB_ENTRYPOINTS);
        fs::write(dir.join("rules.wasm"), wat::core_server_wat("", &body)).unwrap();
    }
    fs::write(dir.join("package.toml"), manifest).unwrap();
    fs::write(dir.join("data.toml"), data).unwrap();
    base_packages(&[dir.into()]).unwrap()
}

#[test]
fn base_founders_and_legacy_records_require_corresponding_backing_kinds() {
    let dir = tempfile::tempdir().unwrap();
    let path = frozen(dir.path());
    let mut live = Server::new(&config());
    load_world(live.app.world_mut(), &path).unwrap();
    let before = world_state_hash(live.app.world_mut());
    for (name, from, to) in [
        ("meadow_grass", "plant", "aaa.extra:opaque"),
        ("meadow_grass", "plant", "noumena.base:animal"),
        ("meadow_grazer", "animal", "aaa.extra:opaque"),
        ("meadow_grazer", "animal", "noumena.base:plant"),
    ] {
        let original = format!("noumena.base:{name}");
        let species = ECOLOGY
            .split("[[definitions]]")
            .find(|s| s.trim_start().starts_with(&format!("id = \"{original}\"")))
            .unwrap();
        let replacement = species
            .replacen(
                &format!("id = \"{original}\""),
                &format!("id='aaa.extra:replacement'\nreplaces='{original}'"),
                1,
            )
            .replace(
                &format!("component = \"noumena.base:{from}\""),
                &format!("component='{to}'"),
            );
        let defs = format!(
            "[[definitions]]\nid='aaa.extra:opaque'\nkind='component'\nschema={{kind='opaque',version=1,max_bytes=8}}\n[[definitions]]{replacement}"
        );
        let set = extra(dir.path(), &defs, false);
        let fresh =
            noumena_server::build_fresh_server_app_with_packages(&Default::default(), set.clone())
                .map(drop)
                .expect_err("incompatible fresh binding");
        let legacy = load_world_with_packages(live.app.world_mut(), &path, set).unwrap_err();
        for err in [fresh, legacy] {
            assert!(err.contains(&original) && err.contains("schema"), "{err}");
        }
        assert_eq!(world_state_hash(live.app.world_mut()), before);
    }
}

mod derived;
mod reload;
mod saved;
