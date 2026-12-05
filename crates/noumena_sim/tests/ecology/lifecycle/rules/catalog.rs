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
    let mut data = String::new();
    for (kind, width, appearance) in [
        ("plant", 40, "meadow_grass"),
        ("animal", 61, "meadow_grazer"),
    ] {
        for label in ["vacant", "occupied"] {
            data.push_str(&format!("[[definitions]]\nid='z.garden:{label}_{kind}'\nkind='component'\nschema={{kind='{kind}',version=1,max_bytes={width}}}\n"));
        }
        data.push_str(&format!("[[definitions]]\nid='z.garden:{kind}'\nkind='species'\ncomponent='z.garden:occupied_{kind}'\nappearance='noumena.base:{appearance}_appearance'\n[definitions.profile]\nname='z.garden:{kind}'\n[definitions.profile.parameters]\n"));
    }
    let dir = addon(&data);
    for guest in [false, true] {
        let mut outcomes = Vec::new();
        for extra in [false, true] {
            let mut app = garden(EcologyConfig::default());
            app.add_plugins(ModPlugin);
            seed(&mut app, 0).unwrap();
            founders(&mut app, 0).unwrap();
            let roots = if extra {
                vec![dir.path().into()]
            } else {
                vec![]
            };
            let set = Arc::new(base_packages(&roots).unwrap());
            assert!(
                install_mods(app.world_mut(), base(guest), set.clone())
                    .unwrap()
                    .is_empty()
            );
            let state = app.world().resource::<ModRuntime>().state();
            let catalog = Catalog::read(state.package("noumena.base").unwrap()).unwrap();
            for (kind, components) in [("plant", &catalog.plants), ("animal", &catalog.animals)] {
                let mut bound =
                    BTreeSet::from([set.registry().id(&format!("noumena.base:{kind}")).unwrap()]);
                if extra {
                    bound.insert(
                        set.registry()
                            .id(&format!("z.garden:occupied_{kind}"))
                            .unwrap(),
                    );
                }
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
            outcomes.push((life.plants().clone(), life.animals().clone()));
        }
        assert_eq!(outcomes[0], outcomes[1]);
    }
}
