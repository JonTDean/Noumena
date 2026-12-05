//! Mods over the engine's ecology, in a default world seeded with founders: its base species
//! take the IDs the installed registry gives them, its records share one ID space with mod
//! entities and count against the shared quotas, and mods read and write them through public
//! schemas.
mod guest;
mod ids;
mod reader;
mod reads;
mod spatial;
mod writes;

use crate::fixtures::{EcologyPlugin, SEED};
use crate::package::write_test_mod;
use bevy_app::App;
use bevy_ecs::prelude::Mut;
use noumena_mod_host::{
    package::PackageSet,
    runtime::{NativeRule, Runtime, SandboxEngine},
};
use noumena_sim::ecology::{BaseSpecies, EcologyConfig, EcologyState, seed_animals, seed_habitat};
use noumena_sim::{ModPlugin, SimPlugin, TickPacing, WorldPlugin, install_mods};
use noumena_world::{ChunkStore, MaterialRegistry, WorldConfig, WorldGen};
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};

/// A default world with a seeded ecology and mod scheduling, before any mod is installed.
pub fn ecology_app() -> App {
    let mut app = unseeded_app();
    app.world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            world.resource_scope(|world, mut state: Mut<EcologyState>| {
                let generator = world.resource::<WorldGen>();
                let registry = world.resource::<MaterialRegistry>();
                let config = world.resource::<EcologyConfig>();
                seed_habitat(generator, &mut store, registry, config, &mut state, 0)
                    .expect("plants");
                seed_animals(generator, &mut store, registry, config, &mut state, 0)
                    .expect("animals");
            });
        });
    app
}

/// A default world whose ecology has no habitat yet, with mod scheduling.
pub fn unseeded_app() -> App {
    let config = WorldConfig::default();
    let (seed, pacing, max_ticks) = (SEED, TickPacing::Unlimited, None);
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed,
            pacing,
            max_ticks,
        },
        WorldPlugin { seed, config },
        EcologyPlugin,
        ModPlugin,
    ));
    app
}

/// Installs `aa.m`, whose one definition sorts before every base one, beside the base package
/// if `base` and `t.m` running `rule` if given. Returns the base species' IDs it should bind.
pub fn install(app: &mut App, base: bool, rule: Option<NativeRule>) -> Result<BaseSpecies, String> {
    let dir = tempfile::tempdir().expect("temp dir");
    let early = dir.path().join("aa.m");
    fs::create_dir_all(&early).expect("package dir");
    let manifest = "id = 'aa.m'\nversion = '1.0.0'\napi = { major = 0, minor = 1 }\n";
    let manifest = format!("{manifest}data = ['data.toml']\n");
    fs::write(early.join("package.toml"), manifest).expect("manifest");
    let data = "[[definitions]]\nid = 'aa.m:note'\nkind = 'component'\n";
    let data = format!("{data}schema = {{ kind = 'opaque', version = 1, max_bytes = 8 }}\n");
    fs::write(early.join("data.toml"), data).expect("data");
    let mut roots = vec![early];
    let mut natives: BTreeMap<String, NativeRule> = BTreeMap::new();
    if base {
        roots.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base"));
        natives.insert(
            "noumena.base".into(),
            Box::new(noumena_base_rules::BaseRules),
        );
    }
    if let Some(rule) = rule {
        roots.push(write_test_mod(dir.path()));
        natives.insert("t.m".into(), rule);
    }
    let set = PackageSet::load(&roots).expect("valid package set");
    let registry = set.registry();
    let resolved = BaseSpecies::resolve(|name| registry.id(name));
    let engine = SandboxEngine::new().expect("sandbox engine");
    let runtime = Runtime::from_package_set(&engine, &set, natives).expect("runtime");
    let faults = install_mods(app.world_mut(), runtime, Arc::new(set))?;
    assert!(faults.is_empty(), "{faults:?}");
    resolved
}

pub fn species(app: &App) -> (Vec<u32>, Vec<u32>) {
    let ecology = app.world().resource::<EcologyState>();
    let plants = ecology.plants().values().map(|plant| plant.species.0);
    let animals = ecology.animals().values().map(|animal| animal.species.0);
    (plants.collect(), animals.collect())
}
