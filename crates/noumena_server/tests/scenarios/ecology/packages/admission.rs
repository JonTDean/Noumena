use super::*;
use noumena_save::{SaveData, SaveReader, write_session};
use noumena_sim::{SimSpeed, ecology::MEADOW_GRAZER};

#[test]
fn complete_candidate_checks_package_registry_and_new_public_profiles_before_publishing() {
    let dir = tempfile::tempdir().unwrap();
    let base = base_packages(&[]).unwrap();
    let mut live = Server::new(&config());
    let view =
        load_world_with_packages(live.app.world_mut(), &frozen(dir.path()), base.clone()).unwrap();
    live.send(ClientMessage::SetSpeed(SimSpeed::Paused));
    let path = dir.path().join("current");
    save_world(live.app.world_mut(), &path, view).unwrap();
    let mut reader = SaveReader::open(&path).unwrap();
    let header = reader.header().clone();
    let hashes = reader.chunk_hashes().unwrap().to_vec();
    let sleep = reader.liquid_sleep().to_vec();
    let (native, mods) = reader.take_session().unwrap();
    let chunks = reader
        .coords()
        .into_iter()
        .map(|c| (c, reader.chunk(c).unwrap().unwrap()))
        .collect();
    let terrain = SaveData { header, chunks };
    let before = world_state_hash(live.app.world_mut());
    let bad = dir.path().join("bad");
    let mutations: &[fn(&mut noumena_save::mods::Envelope)] = &[
        |m| {
            m.packages[0].content ^= 1;
        },
        |m| {
            m.packages[0].id = "absent.package".into();
        },
        |m| {
            m.names.pop();
        },
        |m| {
            m.names[1] = m.names[0].clone();
        },
        |m| {
            m.systems[0].1 = Some((0, u64::MAX));
        },
        |m| {
            m.records.push(noumena_save::mods::Row {
                entity: 3,
                component: m
                    .names
                    .iter()
                    .position(|n| n == "noumena.base:plant")
                    .unwrap() as u32,
                payload: vec![],
            });
        },
    ];
    for change in mutations {
        let mut damaged = mods.clone();
        change(&mut damaged);
        write_session(&bad, &terrain, &sleep, Some(&hashes), &native, &damaged).unwrap();
        let messages = live.send(ClientMessage::Load(bad.clone()));
        assert!(
            messages
                .iter()
                .any(|m| matches!(m, noumena_server::ServerMessage::LoadResult(Err(_)))),
            "{messages:?}"
        );
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, noumena_server::ServerMessage::WorldReset { .. }))
        );
        assert_eq!(world_state_hash(live.app.world_mut()), before);
    }
    for target in [0, mods.last_id + 1] {
        let mut damaged = native.clone();
        damaged.animals[0].activity = noumena_save::ecology::Activity::Seeking(target);
        write_session(&bad, &terrain, &sleep, Some(&hashes), &damaged, &mods).unwrap();
        let err = load_world_with_packages(live.app.world_mut(), &bad, base.clone()).unwrap_err();
        assert!(err.contains("unissued"), "{err}");
        assert_eq!(world_state_hash(live.app.world_mut()), before);
    }
    let replacement = packages(dir.path(), "1.0.0", 1, "ignore");
    let error = load_world_with_packages(live.app.world_mut(), &path, replacement).unwrap_err();
    assert!(error.contains("noumena.base:plants"), "{error}");
    assert!(error.contains("start a fresh world"), "{error}");
    assert_eq!(world_state_hash(live.app.world_mut()), before);

    let addon = dir.path().join("profile");
    std::fs::create_dir(&addon).unwrap();
    std::fs::write(addon.join("package.toml"),"id='aaa.test'\nversion='1.0.0'\napi={major=0,minor=1}\ndata=['data.toml']\ndependencies={'noumena.base'='*'}").unwrap();
    let source = include_str!("../../../../../../content/base/data/ecology.toml");
    let (_, profile) = source
        .split_once("id = \"noumena.base:meadow_grazer\"\nkind = \"species\"")
        .unwrap();
    let original = base.registry().id(MEADOW_GRAZER).unwrap();
    let base_state = mods.packages[0].state.as_ref().unwrap();
    for budget in [2049, 2048] {
        let defs = format!(
            "[[definitions]]\nid='aaa.test:deer'\nkind='species'\n{}",
            profile.replace(
                "path_node_budget = 2048",
                &format!("path_node_budget = {budget}")
            )
        );
        std::fs::write(addon.join("data.toml"), defs).unwrap();
        let set = base_packages(std::slice::from_ref(&addon)).unwrap();
        let result = load_world_with_packages(live.app.world_mut(), &path, set.clone());
        if budget == 2049 {
            assert!(result.unwrap_err().contains("path_node_budget"));
            assert_eq!(world_state_hash(live.app.world_mut()), before);
            let legacy = load_world_with_packages(live.app.world_mut(), &frozen(dir.path()), set);
            assert!(legacy.unwrap_err().contains("path_node_budget"));
            assert_eq!(world_state_hash(live.app.world_mut()), before);
        } else {
            result.unwrap();
            let world = live.app.world();
            let runtime = world.resource::<ModRuntime>();
            assert_eq!(
                runtime.packages().registry().id(MEADOW_GRAZER),
                Some(original)
            );
            assert_eq!(
                runtime.packages().registry().id("aaa.test:deer"),
                Some(mods.names.len() as u32)
            );
            assert_ne!(runtime.state().package("noumena.base").unwrap(), base_state);
            assert_eq!(world.resource::<EcologyState>().last_id(), 8);
            assert_eq!(*world.resource::<SimSpeed>(), SimSpeed::Paused);
        }
    }
}
