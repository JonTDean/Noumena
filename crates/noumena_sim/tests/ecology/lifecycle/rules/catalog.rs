//! Catalog admission and species bindings through the same shipped base rule on both backends.
use super::{founders, garden, seed, wasm};
use noumena_base_rules::{BaseRules, profile::Catalog};
use noumena_mod_host::{
    package::Phase,
    runtime::{PackageRule, Runtime, SystemStatus},
};
use noumena_sim::{
    EngineAdapter, ModDiagnostics, ModPlugin, ModRuntime, base_packages,
    ecology::{EcologyConfig, EcologyState},
    install_mods, run_tick,
};
use std::{collections::BTreeSet, fs, sync::Arc};

fn addon(data: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("package.toml"), "id='z.garden'\nversion='1.0.0'\napi={major=0,minor=1}\ndependencies={'noumena.base'='*'}\ndata=['data.toml']\n").unwrap();
    fs::write(dir.path().join("data.toml"), data).unwrap();
    dir
}

fn base(guest: bool) -> Runtime<EngineAdapter> {
    let rule = if guest {
        wasm::rule()
    } else {
        PackageRule::Native(Box::new(BaseRules))
    };
    Runtime::new(
        vec![("noumena.base".into(), rule)],
        vec![
            ("noumena.base:plants".into(), Phase::Plants),
            ("noumena.base:animals".into(), Phase::Animals),
        ],
    )
    .unwrap()
}

#[test]
fn unused_components_do_not_change_garden_queries_or_growth() {
    const UNUSED_COMPONENTS_PER_KIND: usize = 256;
    let mut data = String::new();
    let mut unused = String::new();
    for (kind, width, appearance) in [
        ("plant", 40, "meadow_grass"),
        ("animal", 61, "meadow_grazer"),
    ] {
        let component = |name| {
            format!(
                "[[definitions]]\nid='z.garden:{name}'\nkind='component'\nschema={{kind='{kind}',version=1,max_bytes={width}}}\n"
            )
        };
        data.push_str(&component(format!("occupied_{kind}")));
        for index in 0..UNUSED_COMPONENTS_PER_KIND {
            unused.push_str(&component(format!("vacant_{kind}_{index}")));
        }
        data.push_str(&format!("[[definitions]]\nid='z.garden:{kind}'\nkind='species'\ncomponent='z.garden:occupied_{kind}'\nappearance='noumena.base:{appearance}_appearance'\n[definitions.profile]\nname='z.garden:{kind}'\n[definitions.profile.parameters]\n"));
    }
    let control = addon(&data);
    let expanded = addon(&(data + &unused));
    static CALLS: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
    for guest in [false, true] {
        let mut outcomes = Vec::new();
        for extra in [false, true] {
            let mut app = garden(EcologyConfig::default());
            app.add_plugins(ModPlugin);
            seed(&mut app, 0).unwrap();
            founders(&mut app, 0).unwrap();
            let dir = if extra { &expanded } else { &control };
            let set = Arc::new(base_packages(&[dir.path().into()]).unwrap());
            assert!(
                install_mods(app.world_mut(), base(guest), set.clone())
                    .unwrap()
                    .is_empty()
            );
            let state = app.world().resource::<ModRuntime>().state();
            let catalog = Catalog::read(state.package("noumena.base").unwrap()).unwrap();
            for (kind, components) in [("plant", &catalog.plants), ("animal", &catalog.animals)] {
                for index in 0..UNUSED_COMPONENTS_PER_KIND {
                    let name = format!("z.garden:vacant_{kind}_{index}");
                    assert_eq!(set.registry().id(&name).is_some(), extra, "{name}");
                }
                let mut bound =
                    BTreeSet::from([set.registry().id(&format!("noumena.base:{kind}")).unwrap()]);
                bound.insert(
                    set.registry()
                        .id(&format!("z.garden:occupied_{kind}"))
                        .unwrap(),
                );
                assert_eq!(components, &bound);
            }
            for (kind, components) in [
                ("plant", &catalog.grass_components),
                ("animal", &catalog.grazer_components),
            ] {
                assert_eq!(
                    *components,
                    BTreeSet::from([set.registry().id(&format!("noumena.base:{kind}")).unwrap()])
                );
            }
            app.insert_resource(noumena_sim::ModProbe {
                allocation_counters: || (0, 0),
                observe: |_, _, work| CALLS.lock().unwrap().push(work.calls),
            });
            for _ in 0..128 {
                assert!(run_tick(app.world_mut()));
            }
            assert!(app.world().resource::<ModDiagnostics>().0.is_empty());
            assert!(
                app.world()
                    .resource::<ModRuntime>()
                    .state()
                    .systems()
                    .all(|(_, s)| s == SystemStatus::Enabled)
            );
            let life = app.world().resource::<EcologyState>();
            let calls = std::mem::take(&mut *CALLS.lock().unwrap());
            assert_eq!(calls.len(), 4 * 128);
            outcomes.push((life.plants().clone(), life.animals().clone(), calls));
        }
        assert_eq!(outcomes[0], outcomes[1]);
    }
}

#[test]
fn foreign_grazer_path_budget_is_validated_before_its_first_tick() {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/base/data/ecology.toml"
    ));
    let (_, spec) = source
        .split_once("id = \"noumena.base:meadow_grazer\"\nkind = \"species\"")
        .unwrap();
    let limit = noumena_mod_sdk::abi::MAX_PATH_NODES;
    for guest in [false, true] {
        for nodes in [limit, limit + 1] {
            let data = format!(
                "[[definitions]]\nid='z.garden:deer'\nkind='species'\n{}",
                spec.replace(
                    "path_node_budget = 2048",
                    &format!("path_node_budget = {nodes}")
                )
            );
            let dir = addon(&data);
            let set = Arc::new(base_packages(&[dir.path().into()]).unwrap());
            let mut app = garden(EcologyConfig::default());
            app.add_plugins(ModPlugin);
            let faults = install_mods(app.world_mut(), base(guest), set).unwrap();
            assert_eq!(app.world().resource::<noumena_core::SimTick>().get(), 0);
            if nodes == limit {
                assert!(faults.is_empty(), "{faults:?}");
            } else {
                assert_eq!(faults.len(), 1);
                let fault = &faults[0];
                assert_eq!(fault.code, noumena_mod_sdk::FaultCode::Malformed);
                assert!(
                    fault.message.contains("z.garden:deer")
                        && fault.message.contains("path_node_budget"),
                    "{fault:?}"
                );
            }
        }
    }
}

#[test]
fn production_session_uses_the_declared_base_wasm_and_restores_its_catalog() {
    use noumena_mod_host::package::PackageSet;
    use noumena_sim::world::modding::session::{initialize_session, restore_mods, snapshot_mods};

    let native = base_packages(&[]).unwrap();
    let base = native.package("noumena.base").unwrap();
    let bytes = wasm::build_component("noumena_base_rules", &[]);
    let manifest = std::str::from_utf8(base.file("package.toml").unwrap())
        .unwrap()
        .replace("data =", "server='base.wasm'\ndata =");
    let mut files: Vec<_> = base
        .files()
        .filter(|(name, _)| *name != "package.toml")
        .collect();
    files.extend([
        ("package.toml", manifest.as_bytes()),
        ("base.wasm", bytes.as_slice()),
    ]);
    let set = Arc::new(PackageSet::with_embedded(&files, &[]).unwrap());
    let mut app = garden(EcologyConfig::default());
    initialize_session(app.world_mut(), set.clone(), None).unwrap();
    let envelope = snapshot_mods(app.world_mut()).unwrap();
    assert!(!envelope.packages[0].state.as_ref().unwrap().is_empty());
    let mut resumed = garden(EcologyConfig::default());
    restore_mods(resumed.world_mut(), set, envelope).unwrap();
    assert!(run_tick(resumed.world_mut()));
    assert!(run_tick(app.world_mut()));
    assert_eq!(
        noumena_sim::world_state_hash(app.world_mut()),
        noumena_sim::world_state_hash(resumed.world_mut())
    );
}
