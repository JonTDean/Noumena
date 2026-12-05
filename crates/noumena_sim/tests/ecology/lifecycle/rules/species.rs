use super::super::{garden, seed};
use noumena_mod_host::{
    package::Phase,
    runtime::{PackageRule, Runtime},
};
use noumena_mod_sdk::{Chunk, Host, HostResult, MigrationHost, PlanHost, Rule};
use noumena_mod_sdk::{
    ComponentId, Coord, SpeciesId,
    abi::Command,
    schema::{Activity, Animal, DefinitionKey, Plant},
};
use noumena_sim::{
    ModDiagnostics, ModPlugin,
    ecology::{EcologyConfig, EcologyState},
    install_mods, run_tick,
};
use noumena_world::WorldGen;
use std::{fs, sync::Arc};

struct Founder {
    position: Coord,
}

impl Rule for Founder {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        let keys = ["z.test:plant", "z.test:grass", "z.test:herd", "z.test:buck"]
            .map(|n| DefinitionKey::Name(n.into()));
        let defs = host.definitions(&keys)?;
        let component = ComponentId(defs[0].as_ref().unwrap().id);
        let plant = Plant {
            species: SpeciesId(defs[1].as_ref().unwrap().id),
            position: self.position,
            biomass: 4,
            age_ticks: 0,
            growth_remainder: 0,
            last_accounted: 0,
            next_update: 1,
        };
        host.submit(&[Command::Spawn {
            component,
            payload: &plant.encode(),
        }])?;
        let grazer = Animal {
            species: SpeciesId(defs[3].as_ref().unwrap().id),
            position: self.position,
            hunger: 127,
            fatigue: 0,
            age_ticks: 700,
            reproduce_after: 0,
            activity: Activity::Wandering,
            last_accounted: 0,
            next_update: 1,
        };
        host.submit(&[Command::Spawn {
            component: ComponentId(defs[2].as_ref().unwrap().id),
            payload: &grazer.encode()?,
        }])?;
        Ok(Vec::new())
    }
    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(vec![])
    }
    fn run(&self, _: &mut dyn Host, _: &str, _: &[u8]) -> HostResult<Vec<u8>> {
        Ok(vec![])
    }
    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, _: &[u8]) -> HostResult<Vec<u8>> {
        Ok(vec![])
    }
}

#[test]
fn a_full_external_species_on_its_own_component_spreads_by_its_profile() {
    external(false);
}
#[test]
fn the_wasm_base_spreads_the_same_external_species_by_its_profile() {
    external(true);
}
fn external(guest: bool) {
    let mut app = garden(EcologyConfig {
        initial_plants: 0,
        initial_animals: 0,
        plants_per_chunk: 2,
        ..Default::default()
    });
    app.add_plugins(ModPlugin);
    seed(&mut app, 0).unwrap();
    let habitat = app.world().resource::<EcologyState>().habitat().unwrap();
    let p = (habitat.min + habitat.max) / 2;
    let z = app.world().resource::<WorldGen>().surface_level(p.x, p.y);
    let position = Coord { x: p.x, y: p.y, z };
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("package.toml"), "id = 'z.test'\nversion = '1.0.0'\napi = {major=0, minor=1}\ndependencies = {'noumena.base'='*'}\ndata = ['data.toml']\n").unwrap();
    let mut data = String::new();
    for i in 0..260 {
        data.push_str(&format!(
            "[[definitions]]\nid='z.test:aaa{i}'\nkind='event'\n"
        ));
    }
    data.push_str("[[definitions]]\nid='z.test:plant'\nkind='component'\nschema={kind='plant', version=1, max_bytes=40}\n
[[definitions]]\nid='z.test:grass'\nkind='species'\ncomponent='z.test:plant'\nappearance='noumena.base:meadow_grass_appearance'\n
[definitions.profile]\nname='noumena.base:meadow_grass'\n[definitions.profile.parameters]\nplant_interval=2\ngrowth_ticks=1\nmature_biomass=4\nlifespan=100\noffspring_biomass=2\n");
    data.push_str("[[definitions]]\nid='z.test:herd'\nkind='component'\nschema={kind='animal',version=1,max_bytes=61}\n[[definitions]]\nid='z.test:buck'\nkind='species'\ncomponent='z.test:herd'\nappearance='noumena.base:meadow_grazer_appearance'\n[definitions.profile]\nname='noumena.base:meadow_grazer'\n");
    let meadow = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../content/base/data/ecology.toml"
    ));
    let (_, parameters) = meadow
        .split_once("name = \"noumena.base:meadow_grazer\"")
        .unwrap();
    data.push_str(
        &parameters
            .replace("reproduction_meal = 4", "reproduction_meal = 2")
            .replace("offspring_hunger = 64", "offspring_hunger = 19"),
    );
    fs::write(root.join("data.toml"), data).unwrap();
    let set = noumena_sim::base_packages(&[root.into()]).unwrap();
    let species = SpeciesId(set.registry().id("z.test:grass").unwrap());
    let grazer = SpeciesId(set.registry().id("z.test:buck").unwrap());
    assert!(species.0 > 255 && grazer.0 > 255);
    let base = if guest {
        super::wasm::rule()
    } else {
        PackageRule::Native(Box::new(noumena_base_rules::BaseRules))
    };
    let packages = vec![
        ("noumena.base".into(), base),
        (
            "z.test".into(),
            PackageRule::Native(Box::new(Founder { position })),
        ),
    ];
    let runtime = Runtime::new(
        packages,
        vec![
            ("noumena.base:plants".into(), Phase::Plants),
            ("noumena.base:animals".into(), Phase::Animals),
        ],
    )
    .unwrap();
    assert!(
        install_mods(app.world_mut(), runtime, Arc::new(set))
            .unwrap()
            .is_empty()
    );
    assert!(run_tick(app.world_mut()));
    let faults = &app.world().resource::<ModDiagnostics>().0;
    assert!(faults.is_empty(), "{faults:?}");
    let state = app.world().resource::<EcologyState>();
    assert_eq!(state.population_counts(), (2, 2));
    assert_eq!(state.plants()[&1].biomass, 0);
    let young = state.animals()[&4];
    assert_eq!(
        (young.species, young.hunger, young.last_accounted),
        (grazer, 19, 1)
    );
    let child = state.plants()[&3];
    assert_eq!(
        (child.species, child.biomass, child.last_accounted),
        (species, 2, 1)
    );
    assert_eq!(
        child.position.distance_squared(state.plants()[&1].position),
        1
    );
}

#[test]
fn the_terminal_plant_update_commits_once_through_the_host() {
    let mut app = garden(EcologyConfig {
        initial_plants: 1,
        ..Default::default()
    });
    app.add_plugins(ModPlugin);
    let before = u64::MAX - 1;
    app.insert_resource(noumena_core::SimTick(before));
    seed(&mut app, before).unwrap();
    let set = noumena_sim::base_packages(&[]).unwrap();
    let runtime = Runtime::new(
        vec![(
            "noumena.base".into(),
            PackageRule::Native(Box::new(noumena_base_rules::BaseRules)),
        )],
        vec![("noumena.base:plants".into(), Phase::Plants)],
    )
    .unwrap();
    assert!(
        install_mods(app.world_mut(), runtime, Arc::new(set))
            .unwrap()
            .is_empty()
    );
    let age = app.world().resource::<EcologyState>().plants()[&1].age_ticks;
    assert!(run_tick(app.world_mut()));
    let faults = &app.world().resource::<ModDiagnostics>().0;
    assert!(faults.is_empty(), "{faults:?}");
    let p = app.world().resource::<EcologyState>().plants()[&1];
    assert_eq!(
        (p.age_ticks, p.last_accounted, p.next_update),
        (age + 1, u64::MAX, u64::MAX)
    );
    assert!(!run_tick(app.world_mut()));
    assert_eq!(app.world().resource::<EcologyState>().plants()[&1], p);
}
