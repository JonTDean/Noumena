//! A package can replace either ecology phase. The other base rule continues to run.
mod catalog;
mod refusal;
mod species;
pub(super) mod wasm;
use super::{garden, seed};
use crate::animals::founders;
use bevy_app::App;
use noumena_mod_host::{
    package::PackageSet,
    runtime::{NativeRule, Runtime, SandboxEngine},
};
use noumena_mod_sdk::{Chunk, Host, HostResult, MigrationHost, PlanHost, Rule};
use noumena_sim::{
    ModDiagnostics, ModPlugin,
    ecology::{EcologyConfig, EcologyState},
    install_mods, run_tick,
};
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};

struct Idle;
impl Rule for Idle {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }
    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }
    fn run(&self, _: &mut dyn Host, _: &str, _: &[u8]) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }
    fn migrate(
        &self,
        _: &mut dyn MigrationHost,
        _: u32,
        _: u32,
        state: &[u8],
    ) -> HostResult<Vec<u8>> {
        Ok(state.to_vec())
    }
}

fn replaced(phase: &str) -> App {
    let mut app = garden(EcologyConfig::default());
    app.add_plugins(ModPlugin);
    seed(&mut app, 0).unwrap();
    founders(&mut app, 0).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let manifest = format!(
        "id = 'custom.idle'\nversion = '1.0.0'\napi = {{ major = 0, minor = 1 }}\n\
        [dependencies]\n'noumena.base' = '*'\n\
        [[systems]]\nid = 'custom.idle:hold'\nphase = '{phase}'\nreplaces = ['noumena.base:{phase}']\n"
    );
    fs::write(temp.path().join("package.toml"), manifest).unwrap();
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let set = PackageSet::load(&[base, temp.path().into()]).unwrap();
    assert_eq!(
        set.replacement(&format!("noumena.base:{phase}")),
        Some("custom.idle:hold")
    );
    let rules: BTreeMap<String, NativeRule> = BTreeMap::from([
        ("custom.idle".into(), Box::new(Idle) as NativeRule),
        (
            "noumena.base".into(),
            Box::new(noumena_base_rules::BaseRules) as NativeRule,
        ),
    ]);
    let runtime = Runtime::from_package_set(&SandboxEngine::new().unwrap(), &set, rules).unwrap();
    let faults = install_mods(app.world_mut(), runtime, Arc::new(set)).unwrap();
    assert!(faults.is_empty(), "{faults:?}");
    app
}

#[test]
fn a_replacement_suppresses_exactly_its_original_phase() {
    for phase in ["plants", "animals"] {
        let mut app = replaced(phase);
        // Plant growth and animal feeding can both change plants, so use the plants' scheduled
        // deadline as a direct observation of the growth rule.
        let before = app.world().resource::<EcologyState>();
        let (plant_id, animal_id) = (
            *before.plants().keys().next().unwrap(),
            *before.animals().keys().next().unwrap(),
        );
        let p = before.plants()[&plant_id].next_update;
        let a = before.animals()[&animal_id];
        for _ in 0..70 {
            assert!(run_tick(app.world_mut()));
        }
        let faults = &app.world().resource::<ModDiagnostics>().0;
        assert!(faults.is_empty(), "{faults:?}");
        let after = app.world().resource::<EcologyState>();
        assert_eq!(
            after.plants()[&plant_id].next_update == p,
            phase == "plants"
        );
        assert_eq!(after.animals()[&animal_id] == a, phase == "animals");
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Backend {
    Legacy,
    Native,
    Wasm,
}
impl Backend {
    pub(crate) const ALL: [Self; 3] = [Self::Legacy, Self::Native, Self::Wasm];

    pub(crate) fn install(self, app: &mut App) {
        use noumena_mod_host::{
            package::Phase,
            runtime::{PackageRule, Runtime},
        };
        use noumena_sim::{ModPlugin, base_packages, install_mods};
        let base = match self {
            Self::Legacy => return,
            Self::Native => PackageRule::Native(Box::new(noumena_base_rules::BaseRules)),
            Self::Wasm => wasm::rule(),
        };
        app.add_plugins(ModPlugin);
        let shipped = base_packages(&[]).unwrap();
        // Give both backends the same profile the v0.2 fixture selected. The drop fixture
        // deliberately slows regrowth to keep the final bite observable.
        let package = shipped.package("noumena.base").unwrap();
        let path = "data/ecology.toml";
        let source = std::str::from_utf8(package.file(path).unwrap()).unwrap();
        let cfg = app.world().resource::<EcologyConfig>();
        let profile = source
            .replace(
                "plant_interval = 64",
                &format!("plant_interval = {}", cfg.plant_interval),
            )
            .replace(
                "growth_ticks = 4",
                &format!("growth_ticks = {}", cfg.growth_ticks),
            )
            .replace(
                "mature_biomass = 32",
                &format!("mature_biomass = {}", cfg.mature_biomass),
            )
            .replace("lifespan = 6144", &format!("lifespan = {}", cfg.lifespan));
        let files = package
            .files()
            .map(|(name, bytes)| {
                if name == path {
                    (name, profile.as_bytes())
                } else {
                    (name, bytes)
                }
            })
            .collect::<Vec<_>>();
        let set = PackageSet::with_embedded(&files, &[]).unwrap();
        let runtime = Runtime::new(
            vec![("noumena.base".into(), base)],
            vec![
                ("noumena.base:plants".into(), Phase::Plants),
                ("noumena.base:animals".into(), Phase::Animals),
            ],
        )
        .unwrap();
        let faults = install_mods(app.world_mut(), runtime, std::sync::Arc::new(set)).unwrap();
        assert!(faults.is_empty(), "{faults:?}");
    }
}
