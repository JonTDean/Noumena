use super::{project, success};
use noumena_mod_host::runtime::SystemStatus;
use noumena_server::{
    ServerConfig, build_configured_server_app, camera_tile, reload_packages, save_world, status,
};
use noumena_sim::{
    ModDiagnostics, ModRuntime,
    ecology::{
        EcologyState,
        persistence::{restore_session, snapshot_session},
    },
    run_tick,
};
use std::fs;

#[path = "../../../../content/examples/moss-hare/src/animal_page.rs"]
mod animal_page;

const HARE: &str = "example.creature:moss_hare";

#[test]
fn moss_hare_replays_and_reloads_in_a_replacement_world() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let project = project(
        root,
        "moss-hare",
        &[
            "src/lib.rs",
            "src/animal_page.rs",
            "package.toml",
            "creature.toml",
        ],
    );
    let config = ServerConfig {
        seed: 42,
        mod_paths: vec![project.clone()],
        ..Default::default()
    };
    let mut first = build_configured_server_app(&config).unwrap();
    let mut second = build_configured_server_app(&config).unwrap();
    let species = first
        .world()
        .resource::<ModRuntime>()
        .packages()
        .registry()
        .id(HARE)
        .unwrap();
    let hare = |ecology: &EcologyState| {
        let mut matching = ecology
            .animals()
            .iter()
            .filter(|(_, a)| a.species.0 == species);
        let (&id, &animal) = matching.next().expect("guest spawned a moss hare");
        assert!(matching.next().is_none());
        (id, animal)
    };
    let (spawned, newborn) = hare(first.world().resource());
    assert_eq!(newborn.age_ticks, 0);
    let mut previous = status(&mut first).unwrap();
    for tick in 1..=2 {
        for app in [&mut first, &mut second] {
            assert!(run_tick(app.world_mut()));
            assert!(app.world().resource::<ModDiagnostics>().0.is_empty());
            let (id, animal) = hare(app.world().resource());
            assert_eq!(
                (id, animal.age_ticks, animal.last_accounted),
                (spawned, tick as u32, tick)
            );
        }
        let current = status(&mut first).unwrap();
        assert_ne!(current.state_hash, previous.state_hash);
        assert_eq!(current, status(&mut second).unwrap());
        previous = current;
    }

    // At tick two, hold package identity, runtime state, terrain and every other
    // record constant. Reversing just the guest's age update must change the world hash.
    let world = second.world_mut();
    let ecology = world.resource::<EcologyState>();
    let last = ecology.last_id();
    let mut snapshot = snapshot_session(ecology, world.resource(), *world.resource());
    for age in [2, 1] {
        snapshot
            .animals
            .iter_mut()
            .find(|a| a.id == spawned)
            .unwrap()
            .age_ticks = age;
        let registry = world.resource::<ModRuntime>().packages().registry();
        let (state, _, _) =
            restore_session(snapshot.clone(), last, None, registry, world.resource(), 2).unwrap();
        world.insert_resource(state);
        assert_eq!(
            noumena_sim::world_state_hash(world) == previous.state_hash,
            age == 2
        );
    }

    let manifest = project.join("package.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str("\nreplaces = ['noumena.base:animals']\n");
    fs::write(&manifest, text).unwrap();
    let mut live = build_configured_server_app(&config).unwrap();
    let active = live.world().resource::<ModRuntime>().state();
    assert_eq!(active.system("noumena.base:animals"), None);
    assert_eq!(
        active.system("noumena.base:plants"),
        Some(SystemStatus::Enabled)
    );
    assert_eq!(
        active.system("example.creature:age"),
        Some(SystemStatus::Enabled)
    );
    for _ in 0..2 {
        assert!(run_tick(live.world_mut()));
    }
    let before = status(&mut live).unwrap();
    let rest_period = if cfg!(debug_assertions) {
        let source = project.join("src/lib.rs");
        let original = fs::read_to_string(&source).unwrap();
        let changed = original.replace("REST_PERIOD: u64 = 4", "REST_PERIOD: u64 = 3");
        assert_ne!(original, changed);
        fs::write(source, changed).unwrap();
        success(root, &["build", "moss-hare"]);
        let reload = reload_packages(live.world_mut(), None).unwrap();
        assert_eq!(reload.tick, before.tick);
        assert_ne!(status(&mut live).unwrap().state_hash, before.state_hash);
        3
    } else {
        assert!(
            reload_packages(live.world_mut(), None)
                .unwrap_err()
                .contains("development build")
        );
        4
    };
    let save = root.join("hare.nsave");
    let anchor = camera_tile(live.world());
    save_world(live.world_mut(), &save, anchor).unwrap();
    let mut resumed = build_configured_server_app(&ServerConfig {
        startup_save: Some(save),
        ..config
    })
    .unwrap();
    assert_eq!(status(&mut live).unwrap(), status(&mut resumed).unwrap());
    for tick in 3..=5 {
        for app in [&mut live, &mut resumed] {
            assert!(run_tick(app.world_mut()));
            assert!(app.world().resource::<ModDiagnostics>().0.is_empty());
            let (id, animal) = hare(app.world().resource());
            assert_eq!((id, animal.age_ticks), (spawned, tick));
            assert_eq!(
                animal.activity == noumena_sim::ecology::AnimalActivity::Resting,
                tick.is_multiple_of(rest_period)
            );
        }
        assert_eq!(status(&mut live).unwrap(), status(&mut resumed).unwrap());
    }
}

#[test]
fn moss_hare_checks_query_component_and_schema_even_on_empty_pages() {
    use noumena_mod_sdk::{
        ComponentId, EntityId, FaultCode,
        abi::{Record, encode_records},
    };
    let requested = ComponentId(8);
    let record = Record {
        entity: EntityId::new(7).unwrap(),
        payload: &[0; 61],
    };
    for rows in [&[record][..], &[][..]] {
        let matched = encode_records(requested, 1, rows).unwrap();
        let first = animal_page::first(&matched, requested).unwrap();
        assert_eq!(first.map(|(id, _)| id), rows.first().map(|r| r.entity));
        for (component, version) in [(ComponentId(9), 1), (requested, 2)] {
            let page = encode_records(component, version, rows).unwrap();
            assert_eq!(
                animal_page::first(&page, requested).unwrap_err().code,
                FaultCode::Incompatible
            );
        }
    }

    // A future payload may have a different layout. Its header decides compatibility first.
    let future = Record {
        payload: b"future layout",
        ..record
    };
    let page = encode_records(requested, 2, &[future]).unwrap();
    assert_eq!(
        animal_page::first(&page, requested).unwrap_err().code,
        FaultCode::Incompatible
    );
}
