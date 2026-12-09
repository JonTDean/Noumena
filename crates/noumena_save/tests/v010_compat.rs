//! v0.10 Stabilisation frozen Save Format v8 compatibility & deterministic round-trip tests.

use noumena_save::{
    ColonySaveMeta, EventSaveMeta, FactionSaveMeta, MultiWorldSaveMeta, SAVE_FORMAT_VERSION,
    SaveData, SaveHeader, SaveReader, SavedWorldRecord, SettlementSaveMeta,
    ecology::v3::EcologyData, mods::Envelope, write_session_with_factions,
};

fn sample_data() -> SaveData {
    SaveData {
        header: SaveHeader {
            format_version: SAVE_FORMAT_VERSION,
            game_version: "0.10.0".into(),
            seed: 2026_0010,
            config: [64, 64, 32, 16, 8],
            materials: vec!["noumena.base:air".into(), "noumena.base:granite".into()],
            continent: vec![1, 2, 3, 4],
            tick: 1200,
            speed: 1,
            view: [32, 32, 16],
            awake: vec![[0, 0, 0]],
        },
        chunks: vec![([0, 0, 0], vec![9u8; 64])],
    }
}

#[test]
fn frozen_v010_save_round_trips_deterministically_with_all_extension_blocks() {
    let dir = tempfile::tempdir().unwrap();
    let p1 = dir.path().join("v010_a.noumena");
    let p2 = dir.path().join("v010_b.noumena");
    let data = sample_data();
    let colony = ColonySaveMeta {
        avatar_mode: true,
        avatar_entity: 7,
        embark_site: Some([32, 32, 16]),
        selected: vec![7, 8, 9],
    };
    let events = EventSaveMeta {
        director_tension: 42,
        active_events: 2,
        pinned_extensions: vec!["noumena.base:gate_atlas".into()],
    };
    let worlds = MultiWorldSaveMeta {
        focused_world: 0,
        gate_state: 3,
        gate_research: 100,
        discovered_words: vec!["ember".into(), "verdant".into()],
        worlds: vec![SavedWorldRecord {
            world_id: 1,
            seed: 999,
            words: vec!["ember".into()],
            tick: 1200,
            state_hash: 0xABCD_1234,
            focused: false,
            background_bytes: vec![1, 2, 3],
        }],
    };
    let settlement = SettlementSaveMeta {
        tick: 1200,
        revision: 12,
        state_hash: 0xDEAD_BEEF,
        payload: vec![5, 6, 7, 8],
    };
    let factions = FactionSaveMeta {
        faction_count: 4,
        active_raids: 1,
        state_hash: 0xCAFE_BABE,
        payload: vec![10, 20, 30],
    };
    let eco = EcologyData::default();
    let mods = Envelope::default();

    for path in [&p1, &p2] {
        write_session_with_factions(
            path,
            &data,
            &[],
            None,
            &eco,
            &mods,
            &colony,
            &events,
            &worlds,
            &settlement,
            &factions,
        )
        .unwrap();
    }
    assert_eq!(
        std::fs::read(&p1).unwrap(),
        std::fs::read(&p2).unwrap(),
        "identical v0.10 inputs must emit byte-identical save files"
    );

    let mut reader = SaveReader::open(&p1).unwrap();
    assert_eq!(reader.header().format_version, 8);
    assert_eq!(reader.header().game_version, "0.10.0");
    assert_eq!(reader.take_colony_meta().unwrap(), colony);
    assert_eq!(reader.take_event_meta().unwrap(), events);
    assert_eq!(reader.take_multi_world_meta().unwrap(), worlds);
    assert_eq!(reader.take_settlement_meta().unwrap(), settlement);
    assert_eq!(reader.take_faction_meta().unwrap(), factions);
    assert_eq!(reader.chunk([0, 0, 0]).unwrap().unwrap(), vec![9u8; 64]);
}
