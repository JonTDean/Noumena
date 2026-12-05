//! A package can replace either ecology phase. The other base rule continues to run.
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
