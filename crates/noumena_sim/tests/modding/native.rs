//! Mods over the engine's ecology. Its base species take the IDs the installed registry gives
//! them, which depend on every package installed.
use super::{
    fixtures::{EcologyPlugin, Inert, SEED},
    ticks,
};
use bevy_app::App;
use bevy_ecs::prelude::Mut;
use noumena_mod_host::{
    package::PackageSet,
    runtime::{NativeRule, Runtime, SandboxEngine},
};
use noumena_sim::ecology::{
    BaseSpecies, EcologyConfig, EcologyState, MEADOW_GRASS, seed_animals, seed_habitat,
};
use noumena_sim::{
    ModPlugin, ModRuntime, ModStorage, SimPlugin, TickPacing, WorldPlugin, install_mods,
};
use noumena_world::{ChunkStore, MaterialRegistry, WorldConfig, WorldGen};
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};

/// A default world with a seeded ecology and mod scheduling, before any mod is installed.
fn ecology_app() -> App {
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

/// The base package if `base`, beside `aa.m`, whose one definition sorts before every base one.
fn install(app: &mut App, base: bool) -> Result<BaseSpecies, String> {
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
        natives.insert("noumena.base".into(), Box::new(Inert));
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

fn species(app: &App) -> (Vec<u32>, Vec<u32>) {
    let ecology = app.world().resource::<EcologyState>();
    let plants = ecology.plants().values().map(|plant| plant.species.0);
    let animals = ecology.animals().values().map(|animal| animal.species.0);
    (plants.collect(), animals.collect())
}

#[test]
fn base_species_take_the_ids_the_installed_registry_gives_them() {
    let mut app = ecology_app();
    let (plants, animals) = species(&app);
    assert!(!plants.is_empty() && !animals.is_empty(), "founders");
    let base = install(&mut app, true).expect("installed");
    assert_ne!(base, BaseSpecies::default(), "`aa.m` shifts every base ID");
    assert_eq!(app.world().resource::<EcologyState>().base(), base);
    // Founders are renumbered, and new plants take their parents' new ID.
    let check = |app: &App| {
        let (plants, animals) = species(app);
        assert!(plants.iter().all(|&species| species == base.grass.0));
        assert!(animals.iter().all(|&species| species == base.grazer.0));
    };
    let founders = app.world().resource::<EcologyState>().last_id();
    check(&app);
    ticks(&mut app, 256);
    check(&app);
    let born = app.world().resource::<EcologyState>().last_id() - founders;
    assert!(born > 0, "plants spread");
}

#[test]
fn mods_without_the_base_package_are_refused_over_an_ecology() {
    let mut app = ecology_app();
    let before = species(&app);
    let error = install(&mut app, false).unwrap_err();
    assert!(error.contains(MEADOW_GRASS), "{error}");
    let world = app.world();
    assert!(!world.contains_resource::<ModRuntime>() && !world.contains_resource::<ModStorage>());
    assert_eq!(
        world.resource::<EcologyState>().base(),
        BaseSpecies::default()
    );
    assert_eq!(species(&app), before, "nothing renumbered");
}
