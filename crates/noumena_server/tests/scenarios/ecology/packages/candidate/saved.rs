use super::*;
use noumena_save::{SaveData, SaveReader, mods, write_session};

#[test]
fn saved_species_components_topics_and_statuses_must_predate_added_packages() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v3");
    let mut live = Server::new(&config());
    let view = load_world(live.app.world_mut(), &frozen(dir.path())).unwrap();
    save_world(live.app.world_mut(), &path, view).unwrap();
    let before = world_state_hash(live.app.world_mut());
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
    let defs = "[[definitions]]
id='aaa.extra:animal'
kind='species'
component='noumena.base:animal'
appearance='noumena.base:meadow_grazer_appearance'
[definitions.profile]
name='aaa.extra:animal'
[[definitions]]
id='aaa.extra:note'
kind='component'
schema={kind='opaque',version=1,max_bytes=16}
[[definitions]]
id='aaa.extra:event'
kind='event'";
    let mut set = extra(dir.path(), defs, true);
    set.restore_saved_registry(&mods.packages, &mods.names)
        .unwrap();
    let id = |s| set.registry().id(s).unwrap();
    let bad = dir.path().join("bad");
    for label in ["species", "component", "topic", "system"] {
        let (mut ecology, mut envelope) = (native.clone(), mods.clone());
        match label {
            "species" => ecology.animals[0].species = id("aaa.extra:animal"),
            "component" => envelope.records.push(mods::Row {
                entity: 3,
                component: id("aaa.extra:note"),
                payload: vec![1],
            }),
            "topic" => envelope.events[0].1.push(mods::Event {
                topic: id("aaa.extra:event"),
                payload: vec![2],
            }),
            _ => envelope.systems.insert(
                0,
                (
                    "aaa.extra:check".into(),
                    Some((noumena_mod_sdk::FaultCode::Trap as u32, 1)),
                ),
            ),
        }
        write_session(&bad, &terrain, &sleep, Some(&hashes), &ecology, &envelope).unwrap();
        let err =
            load_world_with_packages(live.app.world_mut(), &bad, set.clone()).expect_err(label);
        assert!(err.contains(label), "{err}");
        assert_eq!(world_state_hash(live.app.world_mut()), before);
    }
    load_world_with_packages(live.app.world_mut(), &path, set).unwrap();
}
