use super::*;

#[test]
fn impossible_animal_decisions_cannot_replace_live_state() {
    let mut live = scenario();
    let (terrain, original) = capture(&live);
    let hashes = live.app.world().resource::<ChunkStore>().chunk_hashes();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("decision");
    for (activity, fatigue, hunger, next) in [
        (Activity::Resting, 100, 130, 11),
        (Activity::Seeking(1), 0, 130, 12),
        (Activity::Seeking(1), 0, 127, 14),
        (Activity::Wandering, 0, 128, 13),
    ] {
        let mut candidate = original.clone();
        let a = &mut candidate.animals[0];
        a.last_accounted = 10;
        a.next_update = next;
        a.activity = activity;
        a.hunger = hunger;
        a.fatigue = fatigue;
        write_save_ecology(&path, &terrain, &[], &hashes, &candidate).unwrap();
        rejected(&mut live, &path);
    }
}

#[test]
fn pending_tier_deadlines_survive_promotion_and_demotion_before_load() {
    let mut live = scenario();
    let (terrain, mut data) = capture(&live);
    let hashes = live.app.world().resource::<ChunkStore>().chunk_hashes();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tier");
    let active = data.view;
    assert!(active.is_some());
    for (view, spacing) in [(None, 4), (active, 64)] {
        data.view = view;
        let a = &mut data.animals[0];
        a.next_update = a.last_accounted + spacing;
        write_save_ecology(&path, &terrain, &[], &hashes, &data).unwrap();
        load_world(live.app.world_mut(), &path).unwrap();
        assert_eq!(capture(&live).1, data);
    }
}
