//! Save Format v8 Factions round-trip persistence test.

use super::super::pawns_cfg;
use noumena_mod_sdk::schema::factions::{FactionCommand, Stance};
use noumena_save::{SAVE_FORMAT_VERSION, SaveReader};
use noumena_server::{build_fresh_server_app, inject_faction_command, load_world, save_world};
use noumena_sim::{run_tick, world_state_hash};

#[test]
fn factions_save_format_v8_round_trip_preserves_metadata_and_hash() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("factions.noumena");
    let mut app = build_fresh_server_app(&pawns_cfg(7171)).unwrap();
    inject_faction_command(
        app.world_mut(),
        FactionCommand::DeclareStance {
            from_faction: 1,
            to_faction: 101,
            stance: Stance::Allied,
        }
        .encode(),
    )
    .unwrap();
    for _ in 0..5 {
        assert!(run_tick(app.world_mut()));
    }
    let hash_before = world_state_hash(app.world_mut());
    save_world(app.world_mut(), &path, bevy_math::IVec3::new(32, 32, 16)).unwrap();

    let mut reader = SaveReader::open(&path).unwrap();
    assert_eq!(reader.header().format_version, SAVE_FORMAT_VERSION);
    let fmeta = reader.take_faction_meta().expect("format-8 faction meta");
    assert!(fmeta.faction_count >= 4);

    let mut loaded = build_fresh_server_app(&pawns_cfg(999)).unwrap();
    load_world(loaded.world_mut(), &path).unwrap();
    assert_eq!(world_state_hash(loaded.world_mut()), hash_before);
}
