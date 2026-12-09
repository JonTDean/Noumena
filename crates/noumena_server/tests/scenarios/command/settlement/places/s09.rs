//! S09 (Save v7 migration, deterministic continuation, and pinned pagination).

use noumena_base_rules::settlement::{QueryCache, SettlementEngine};
use noumena_mod_sdk::schema::settlement::{
    ColonyId, Completeness, QueryRequest, QuerySection, RuleError, SessionId, people::LifeStage,
};
use noumena_save::{
    ColonySaveMeta, EventSaveMeta, MultiWorldSaveMeta, SAVE_FORMAT_VERSION, SaveData, SaveHeader,
    SaveReader, SettlementSaveMeta, write_session_with_settlement,
};

#[test]
fn s09_save_v7_roundtrip_deterministic_continuation_and_pinned_pagination() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    for i in 0..160 {
        eng.people.spawn_resident(
            col,
            &format!("Resident{i}"),
            LifeStage::Adult,
            (i % 5) as u8,
            [10 + (i % 16), 10 + (i / 16), 16],
            i == 0,
        );
    }
    for _ in 0..120 {
        eng.step_tick();
    }

    // Save Format v7 round-trip.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settlement_v7.nsave");
    let payload = postcard::to_stdvec(&eng).unwrap();
    let meta = SettlementSaveMeta {
        tick: eng.tick,
        revision: eng.revision,
        state_hash: eng.state_hash(),
        payload,
    };
    let data = SaveData {
        header: SaveHeader {
            format_version: SAVE_FORMAT_VERSION,
            game_version: "0.5.0".into(),
            seed: 42,
            config: [128, 128, 32, 16, 8],
            materials: Vec::new(),
            continent: Vec::new(),
            tick: eng.tick,
            speed: 1,
            view: [32, 32, 16],
            awake: Vec::new(),
        },
        chunks: vec![([0, 0, 0], vec![1, 2, 3])],
    };
    write_session_with_settlement(
        &path,
        &data,
        &[],
        None,
        &Default::default(),
        &Default::default(),
        &ColonySaveMeta::default(),
        &EventSaveMeta::default(),
        &MultiWorldSaveMeta::default(),
        &meta,
    )
    .unwrap();

    let mut reader = SaveReader::open(&path).unwrap();
    assert_eq!(reader.header().format_version, SAVE_FORMAT_VERSION);
    let loaded = reader.take_settlement_meta().expect("v7 settlement meta");
    assert_eq!(loaded.state_hash, eng.state_hash());
    let mut resumed: SettlementEngine = postcard::from_bytes(&loaded.payload).unwrap();

    // Deterministic continuation hashes match at +1, +60, +600, +7200 ticks!
    for checkpoint in [1u64, 60, 600, 7200] {
        while eng.tick < loaded.tick + checkpoint {
            eng.step_tick();
            resumed.step_tick();
        }
        assert_eq!(
            eng.state_hash(),
            resumed.state_hash(),
            "continuation hash diverged at +{checkpoint} ticks"
        );
    }

    // Pinned pagination while simulation mutates live: 160 rows -> 128 + 32, no missing/dup rows.
    let mut cache = QueryCache::default();
    let p1 = cache
        .query(
            &eng,
            &QueryRequest {
                session: SessionId(1),
                colony: col,
                subject: None,
                section: QuerySection::Dossier,
                cursor: None,
                limit: 128,
                known_revision: None,
            },
        )
        .unwrap();
    assert_eq!(p1.rows.len(), 128);
    assert_eq!(p1.completeness, Completeness::MoreAvailable);

    // Mutate live state between page 1 and page 2!
    eng.people
        .spawn_resident(col, "Latecomer", LifeStage::Adult, 0, [1, 1, 16], false);
    eng.step_tick();

    let p2 = cache
        .query(
            &eng,
            &QueryRequest {
                session: SessionId(1),
                colony: col,
                subject: None,
                section: QuerySection::Dossier,
                cursor: p1.next_cursor,
                limit: 128,
                known_revision: None,
            },
        )
        .unwrap();
    assert_eq!(p2.rows.len(), 32);
    assert_eq!(p2.completeness, Completeness::Complete);

    // Foreign session cursor reuse rejected cleanly.
    let unauth = cache.query(
        &eng,
        &QueryRequest {
            session: SessionId(99),
            colony: col,
            subject: None,
            section: QuerySection::Dossier,
            cursor: p1.next_cursor,
            limit: 128,
            known_revision: None,
        },
    );
    assert_eq!(unauth, Err(RuleError::Unauthorized));
}
