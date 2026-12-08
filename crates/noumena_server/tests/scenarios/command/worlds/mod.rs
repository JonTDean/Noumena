//! v0.7 Many-worlds acceptance tests: word-to-world determinism & traits, Gate progression,
//! inter-world travel, background-tier simulation, full-detail resume, and Save Format v6 round-trip.

use super::pawns_cfg;
use noumena_mod_sdk::schema::worlds::{
    BackgroundWorldRecord, TravelManifest, WorldCommand, decode_world_record, encode_world_command,
};
use noumena_save::{SAVE_FORMAT_VERSION, SaveReader};
use noumena_server::{
    build_fresh_server_app, inject_world_command, load_world, project_worlds, save_world,
};
use noumena_world::{
    ChunkCoord, ContinentMap, MaterialRegistry, WorldConfig, WorldGen, generate_chunk,
    world_from_words,
};
use std::time::Instant;

fn send_world(app: &mut bevy_app::App, cmd: WorldCommand) {
    inject_world_command(app.world_mut(), encode_world_command(&cmd)).unwrap();
}

fn read_worlds(app: &bevy_app::App) -> Vec<BackgroundWorldRecord> {
    let snap = project_worlds(app.world()).expect("worlds snapshot");
    let mut out: Vec<_> = snap
        .worlds
        .iter()
        .filter_map(|(_, b)| decode_world_record(b))
        .collect();
    out.sort_by_key(|w| w.world_id);
    out
}

#[test]
fn words_generate_deterministic_worlds_and_shift_documented_traits() {
    let cfg = WorldConfig {
        width: 1024,
        depth: 1024,
        levels: 48,
        surface_level: 28,
        sea_level: 10,
    };
    let s1 = world_from_words(&["Ember", "Spire", "Iron"]).unwrap();
    let s2 = world_from_words(&["ember", " spire ", "iron"]).unwrap();
    assert_eq!(s1, s2);
    let m1 = ContinentMap::generate_with_traits(s1.seed, &cfg, s1.traits);
    let m2 = ContinentMap::generate_with_traits(s2.seed, &cfg, s2.traits);
    assert_eq!(m1, m2, "same words must generate identical continents");

    let cold_wet = world_from_words(&["frost", "mire"]).unwrap();
    let hot_dry = world_from_words(&["ember", "salt"]).unwrap();
    let mc = ContinentMap::generate_with_traits(cold_wet.seed, &cfg, cold_wet.traits);
    let mh = ContinentMap::generate_with_traits(hot_dry.seed, &cfg, hot_dry.traits);
    let avg_temp = |m: &ContinentMap| -> f64 {
        m.temperature.iter().map(|&t| f64::from(t)).sum::<f64>() / m.temperature.len() as f64
    };
    let avg_moist = |m: &ContinentMap| -> f64 {
        m.moisture.iter().map(|&v| f64::from(v)).sum::<f64>() / m.moisture.len() as f64
    };
    assert!(
        avg_temp(&mh) > avg_temp(&mc) + 15.0,
        "ember+salt should be much warmer than frost+mire"
    );
    assert!(
        avg_moist(&mc) > avg_moist(&mh) + 40.0,
        "frost+mire should be much wetter than ember+salt"
    );

    // Ore-rich words increase ore tiles in generated strata chunks.
    let mut reg_a = MaterialRegistry::default();
    let mut reg_b = MaterialRegistry::default();
    let poor = world_from_words(&["mire", "quiet"]).unwrap();
    let rich = world_from_words(&["iron", "coal", "copper"]).unwrap();
    let wg_poor = WorldGen::new_with_traits(42, cfg.clone(), poor.traits, &mut reg_a).unwrap();
    let wg_rich = WorldGen::new_with_traits(42, cfg, rich.traits, &mut reg_b).unwrap();
    let count_ores = |wg: &WorldGen, reg: &MaterialRegistry| -> usize {
        let ore_ids: Vec<_> = ["coal_ore", "iron_ore", "copper_ore"]
            .into_iter()
            .filter_map(|n| reg.index_of(&format!("noumena.base:{n}")))
            .collect();
        let ch = generate_chunk(wg, ChunkCoord(bevy_math::IVec3::new(16, 16, 0)));
        (0..noumena_world::CHUNK_TILES)
            .filter(|&i| ore_ids.contains(&ch.get(i).material()))
            .count()
    };
    assert!(count_ores(&wg_rich, &reg_b) > count_ores(&wg_poor, &reg_a));
}

#[test]
fn gate_travel_background_progression_resume_and_save_v6_roundtrip() {
    let mut app = build_fresh_server_app(&pawns_cfg(7007)).unwrap();
    // 1. Research and construct the Gate, discover words, and open two word-worlds.
    send_world(&mut app, WorldCommand::ResearchGate { progress: 100 });
    send_world(
        &mut app,
        WorldCommand::BuildGate {
            stone_spent: 100,
            ore_spent: 40,
        },
    );
    send_world(
        &mut app,
        WorldCommand::DiscoverWord {
            word: "spire".into(),
        },
    );
    send_world(
        &mut app,
        WorldCommand::OpenWorld {
            words: vec!["verdant".into(), "iron".into(), "spire".into()],
        },
    );
    send_world(
        &mut app,
        WorldCommand::OpenWorld {
            words: vec!["frost".into(), "quartz".into()],
        },
    );
    app.update();

    let initial = read_worlds(&app);
    assert_eq!(initial.len(), 3, "home + 2 word worlds");
    let target_id = initial[1].world_id;
    let target_seed_expected = world_from_words(&["verdant", "iron", "spire"])
        .unwrap()
        .seed;
    assert_eq!(initial[1].seed, target_seed_expected);

    // 2. Travel pawns and supplies to world #1, then let it live in the background tier.
    send_world(
        &mut app,
        WorldCommand::Travel(TravelManifest {
            from_world: 0,
            to_world: target_id,
            pawns: 12,
            food: 60,
            wood: 40,
            stone: 20,
            ore: 10,
        }),
    );
    for _ in 0..96 {
        app.update();
    }

    let progressed = read_worlds(&app);
    let w1 = progressed.iter().find(|w| w.world_id == target_id).unwrap();
    assert!(!w1.focused);
    assert_eq!(w1.pawn_count, 12);
    assert!(w1.food_stock > 60, "background colony must produce food");
    assert!(w1.wood_stock > 40, "background colony must harvest wood");
    assert!(w1.ore_stock > 10, "background colony must mine ore");
    assert_ne!(w1.state_hash, initial[1].state_hash);

    // 3. Revisit world #1 in full detail; state carries over seamlessly.
    let before_focus_ore = w1.ore_stock;
    send_world(
        &mut app,
        WorldCommand::FocusWorld {
            world_id: target_id,
        },
    );
    app.update();
    let focused_worlds = read_worlds(&app);
    let w1_focused = focused_worlds
        .iter()
        .find(|w| w.world_id == target_id)
        .unwrap();
    assert!(w1_focused.focused);
    assert!(w1_focused.ore_stock >= before_focus_ore);

    // 4. Multi-world Save Format v6 round-trip: identical per-world hashes & warm load <= 5 s.
    let dir = tempfile::tempdir().unwrap();
    let save_path = dir.path().join("multiworld.noumena");
    save_world(
        app.world_mut(),
        &save_path,
        bevy_math::IVec3::new(32, 32, 16),
    )
    .unwrap();

    let mut reader = SaveReader::open(&save_path).unwrap();
    assert_eq!(reader.header().format_version, SAVE_FORMAT_VERSION);
    let saved_meta = reader.take_multi_world_meta().expect("v6 world meta");
    assert_eq!(saved_meta.focused_world, target_id);
    assert_eq!(saved_meta.worlds.len(), 3);
    for (live, disk) in focused_worlds.iter().zip(&saved_meta.worlds) {
        assert_eq!(live.world_id, disk.world_id);
        assert_eq!(live.seed, disk.seed);
        assert_eq!(live.state_hash, disk.state_hash);
    }

    let mut reloaded = build_fresh_server_app(&pawns_cfg(1)).unwrap();
    let load_start = Instant::now();
    load_world(reloaded.world_mut(), &save_path).unwrap();
    assert!(
        load_start.elapsed().as_secs_f64() < 5.0,
        "warm multi-world load must stay under 5 s"
    );
    let restored = read_worlds(&reloaded);
    assert_eq!(restored.len(), focused_worlds.len());
    for (before, after) in focused_worlds.iter().zip(&restored) {
        assert_eq!(before.world_id, after.world_id);
        assert_eq!(before.state_hash, after.state_hash);
        assert_eq!(before.ore_stock, after.ore_stock);
    }
}
