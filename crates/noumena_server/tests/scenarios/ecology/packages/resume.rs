use super::*;
use noumena_mod_host::runtime::{SystemStatus, deterministic_random};
use noumena_mod_sdk::FaultCode;
use noumena_sim::ModStorage;
use noumena_world::WorldGen;

#[test]
fn wasm_counter_events_disabled_rules_and_generic_creature_resume_and_migrate_atomically() {
    let dir = tempfile::tempdir().unwrap();
    let old = packages(dir.path(), "1.0.0", 1, "ignore");
    let mut live = Server::new(&config());
    let view =
        load_world_with_packages(live.app.world_mut(), &frozen(dir.path()), old.clone()).unwrap();
    let path = dir.path().join("v3");
    let inspect = |server: &Server, tick: u64| {
        let w = server.app.world();
        let runtime = w.resource::<ModRuntime>();
        let state = runtime.state().package("zz.test").unwrap();
        let word = |n| u64::from_le_bytes(state[n..n + 8].try_into().unwrap());
        assert_eq!(word(0), tick - 42);
        assert_eq!(
            word(8),
            deterministic_random(
                w.resource::<WorldGen>().seed,
                "zz.test",
                "zz.test:counter",
                tick,
                7,
                tick - 43
            )
        );
        assert_eq!(word(16), u64::from(tick > 43));
        assert_eq!(
            runtime.state().system("zz.test:fault"),
            Some(SystemStatus::Disabled {
                code: FaultCode::Trap,
                tick: 43
            })
        );
        let ecology = w.resource::<EcologyState>();
        assert_eq!(
            ecology.animals()[&10].species.0,
            runtime.packages().registry().id("zz.test:fox").unwrap()
        );
        assert_eq!(ecology.plants()[&3].next_update, 43);
    };
    for tick in 43..=47 {
        assert!(run_tick(live.app.world_mut()));
        inspect(&live, tick);
    }
    save_world(live.app.world_mut(), &path, view).unwrap();
    let mut resumed = Server::new(&config());
    load_world_with_packages(resumed.app.world_mut(), &path, old).unwrap();
    for tick in 48..=51 {
        for s in [&mut live, &mut resumed] {
            assert!(run_tick(s.app.world_mut()));
            inspect(s, tick);
        }
        assert_eq!(
            world_state_hash(live.app.world_mut()),
            world_state_hash(resumed.app.world_mut())
        );
    }
    let before = world_state_hash(live.app.world_mut());
    for (version, schema, hook, expected) in [
        ("1.1.0", 1, "rewrite", "incompatible package"),
        ("2.0.0", 2, "reject", "migrate-state"),
        ("2.0.0", 2, "ignore", "payload"),
    ] {
        let rejected = packages(dir.path(), version, schema, hook);
        let err = load_world_with_packages(live.app.world_mut(), &path, rejected).unwrap_err();
        assert!(err.contains(expected), "{err}");
        assert_eq!(world_state_hash(live.app.world_mut()), before);
    }
    let next = packages(dir.path(), "2.0.0", 2, "rewrite");
    load_world_with_packages(live.app.world_mut(), &path, next).unwrap();
    inspect(&live, 47);
    let w = live.app.world();
    let runtime = w.resource::<ModRuntime>();
    let note =
        noumena_mod_sdk::ComponentId(runtime.packages().registry().id("zz.test:note").unwrap());
    assert_eq!(
        w.resource::<ModStorage>()
            .components
            .get(note, noumena_mod_sdk::EntityId::new(9).unwrap()),
        Some(&b"m"[..])
    );
    assert!(run_tick(live.app.world_mut()));
    inspect(&live, 48);
}

#[test]
fn guest_can_seek_any_issued_target_and_an_unissued_target_refuses_the_whole_candidate() {
    use noumena_sim::ecology::AnimalActivity;
    let dir = tempfile::tempdir().unwrap();
    let mut live = Server::new(&config());
    let legacy = frozen(dir.path());
    let path = dir.path().join("seeking");
    for (mode, target) in [
        ("seek-generic", 9),
        ("seek-animal", 10),
        ("seek-retired", 1),
    ] {
        let set = packages(dir.path(), "1.0.0", 1, mode);
        let view = load_world_with_packages(live.app.world_mut(), &legacy, set.clone()).unwrap();
        save_world(live.app.world_mut(), &path, view).unwrap();
        let before = world_state_hash(live.app.world_mut());
        load_world_with_packages(live.app.world_mut(), &path, set).unwrap();
        assert_eq!(world_state_hash(live.app.world_mut()), before);
        let state = live.app.world().resource::<EcologyState>();
        assert_eq!(
            state.animals()[&10].activity,
            AnimalActivity::Seeking(target)
        );
        assert!(run_tick(live.app.world_mut()));
    }
    let set = packages(dir.path(), "1.0.0", 1, "unissued-target");
    let before = world_state_hash(live.app.world_mut());
    let err = load_world_with_packages(live.app.world_mut(), &legacy, set).unwrap_err();
    assert!(err.contains("unissued"), "{err}");
    assert_eq!(world_state_hash(live.app.world_mut()), before);
}
