#[path = "fixtures.rs"]
mod fixtures;
use noumena_save::{
    ColonySaveMeta, EventSaveMeta, SAVE_FORMAT_VERSION, SaveData, SaveHeader, SaveReader,
    write_session_with_colony, write_session_with_events,
};

#[test]
fn actual_v1_headers_preserve_extensions() {
    for (bytes, sleep, indexed) in fixtures::legacy_cases() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy.nsave");
        std::fs::write(&path, bytes).unwrap();
        let mut reader = SaveReader::open(&path).unwrap();
        assert_eq!(
            reader.header().format_version,
            noumena_save::SAVE_FORMAT_VERSION
        );
        assert_eq!(reader.take_ecology(), Some(Default::default()));
        assert_eq!(reader.take_colony_meta(), None);
        assert_eq!(reader.header().tick, 42);
        assert_eq!(reader.header().awake, [[0, 0, 1]]);
        assert_eq!(
            reader.liquid_sleep(),
            if sleep { &[([0, 0, 1], 3)][..] } else { &[] }
        );
        assert_eq!(reader.chunk_hashes().is_some(), indexed);
        assert_eq!(reader.payload_reads(), 0);
        for coord in [[0, 0, 1], [7, 7, 1]] {
            assert!(!reader.chunk(coord).unwrap().unwrap().is_empty());
        }
    }
}

#[test]
fn format_4_round_trips_colony_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("colony_v4.nsave");
    let data = SaveData {
        header: SaveHeader {
            format_version: noumena_save::SAVE_FORMAT_VERSION,
            game_version: "0.4.0".into(),
            seed: 42,
            config: [64, 64, 32, 16, 8],
            materials: Vec::new(),
            continent: Vec::new(),
            tick: 120,
            speed: 1,
            view: [0; 3],
            awake: Vec::new(),
        },
        chunks: vec![([0, 0, 0], vec![1, 2, 3, 4])],
    };
    let meta = ColonySaveMeta {
        avatar_mode: true,
        avatar_entity: 77,
        embark_site: Some([32, 32, 6]),
        selected: vec![77, 78, 79],
    };
    write_session_with_colony(
        &path,
        &data,
        &[],
        None,
        &Default::default(),
        &Default::default(),
        &meta,
    )
    .unwrap();
    let mut reader = SaveReader::open(&path).unwrap();
    assert_eq!(reader.header().format_version, SAVE_FORMAT_VERSION);
    assert_eq!(reader.take_colony_meta(), Some(meta.clone()));
    assert_eq!(reader.take_event_meta(), None);

    let p5 = dir.path().join("events_v5.nsave");
    let ev = EventSaveMeta {
        director_tension: 185,
        active_events: 14,
        pinned_extensions: vec!["noumena.base:events_panel".into()],
    };
    write_session_with_events(
        &p5,
        &data,
        &[],
        None,
        &Default::default(),
        &Default::default(),
        &meta,
        &ev,
    )
    .unwrap();
    let mut r5 = SaveReader::open(&p5).unwrap();
    assert_eq!(r5.header().format_version, SAVE_FORMAT_VERSION);
    assert_eq!(r5.take_colony_meta(), Some(meta));
    assert_eq!(r5.take_event_meta(), Some(ev));
}
