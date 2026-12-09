//! v0.5 acceptance tests: emergent drought->fire->migration->shortage chain & mod UI panel.

use super::{c, founder_cmd, pawns_cfg, surface_site};
use noumena_mod_sdk::schema::{
    ActiveEventRecord, DirectorState, EventCause, EventCommand, EventKind,
};
use noumena_server::{
    build_fresh_server_app, build_fresh_server_app_with_packages, embark_world,
    inject_event_command, project_events,
};
use noumena_sim::{run_tick, world_state_hash};
use std::collections::BTreeSet;

fn run_emergent_chain(seed: u64) -> (u64, BTreeSet<u8>, u32) {
    let cfg = pawns_cfg(seed);
    let mut app = build_fresh_server_app(&cfg).unwrap();
    let site = surface_site(&mut app);
    embark_world(
        app.world_mut(),
        seed,
        cfg.world.clone(),
        site,
        false,
        vec![founder_cmd(site, "Alden", 0, true)],
    )
    .unwrap();
    inject_event_command(
        app.world_mut(),
        EventCommand::TriggerEvent {
            kind: EventKind::Drought,
            cause: EventCause::Director,
            center: c(site.x, site.y, site.z),
            radius: 16,
            intensity: 5,
            duration: 240,
            custom_tag: 0,
        }
        .encode(),
    )
    .unwrap();

    let mut seen_tags = BTreeSet::new();
    for _ in 0..96 {
        assert!(run_tick(app.world_mut()));
        if let Some(snap) = project_events(app.world()) {
            for (_, raw) in &snap.events {
                if let Ok(ev) = ActiveEventRecord::decode(raw) {
                    seen_tags.insert(ev.kind.to_tag().0);
                }
            }
        }
    }
    let snap = project_events(app.world()).expect("events snapshot");
    let chains = snap
        .director
        .as_deref()
        .and_then(|b| DirectorState::decode(b).ok())
        .map_or(0, |d| d.chain_count);
    (world_state_hash(app.world_mut()), seen_tags, chains)
}

#[test]
fn emergent_chain_drought_fire_migration_food_shortage_reproduces_from_fixed_seed() {
    let (h1, seen1, chains1) = run_emergent_chain(5050);
    let (h2, seen2, chains2) = run_emergent_chain(5050);
    assert_eq!(
        h1, h2,
        "emergent chain must be deterministic for fixed seed"
    );
    assert_eq!(seen1, seen2);
    assert!(
        chains1 >= 3 && chains2 == chains1,
        "expected >= 3 chains, got {chains1}"
    );
    for kind in [
        EventKind::Drought,
        EventKind::Wildfire,
        EventKind::AnimalMigration,
        EventKind::FoodShortage,
    ] {
        assert!(
            seen1.contains(&kind.to_tag().0),
            "expected emergent {} in chain",
            kind.label()
        );
    }
}

#[test]
fn sample_mod_adds_custom_event_and_ui_panel_without_engine_changes() {
    let dir = tempfile::tempdir().unwrap();
    let mod_root = dir.path().join("sample_v05_ui");
    std::fs::create_dir_all(mod_root.join("data")).unwrap();
    std::fs::write(
        mod_root.join("package.toml"),
        "id = \"sample.v05_ui\"\nname = \"Sample v0.5 Event UI Mod\"\nversion = \"0.5.0\"\napi = { major = 0, minor = 3 }\ndata = [\"data/ui.toml\"]\n[dependencies]\n\"noumena.base\" = \">=0.5.0\"\n",
    )
    .unwrap();
    std::fs::write(
        mod_root.join("data/ui.toml"),
        "[[definitions]]\nid = \"sample.v05_ui:seismograph\"\nkind = \"ui-extension\"\n[definitions.extension]\nsurface = \"panel\"\ntitle = \"Volcanic Seismograph\"\nevent_tag = 707\noverlay_color = [235, 92, 52, 128]\n[[definitions.extension.controls]]\nid = \"vent_pressure\"\nlabel = \"Vent Steam\"\naction_code = 77\n",
    )
    .unwrap();

    let cfg = pawns_cfg(5055);
    let set = noumena_sim::base_packages(&[mod_root]).unwrap();
    let mut app = build_fresh_server_app_with_packages(&cfg, set).unwrap();
    let site = surface_site(&mut app);
    inject_event_command(
        app.world_mut(),
        EventCommand::TriggerEvent {
            kind: EventKind::Custom(707),
            cause: EventCause::PlayerOrMod,
            center: c(site.x, site.y, site.z),
            radius: 12,
            intensity: 4,
            duration: 120,
            custom_tag: 707,
        }
        .encode(),
    )
    .unwrap();
    inject_event_command(
        app.world_mut(),
        EventCommand::UiAction {
            extension_id: "sample.v05_ui:seismograph".into(),
            action_code: 77,
            target: c(site.x, site.y, site.z),
        }
        .encode(),
    )
    .unwrap();
    for _ in 0..4 {
        assert!(run_tick(app.world_mut()));
    }
    let snap = project_events(app.world()).expect("events snapshot");
    assert!(
        snap.ui_extensions
            .iter()
            .any(|u| u.id == "sample.v05_ui:seismograph" && u.title == "Volcanic Seismograph"),
        "mod UI panel must be exposed to client"
    );
    assert!(
        snap.events.iter().any(|(_, raw)| {
            ActiveEventRecord::decode(raw).is_ok_and(|e| e.kind == EventKind::Custom(707))
        }),
        "mod custom event must be active"
    );
    let dir_state = DirectorState::decode(snap.director.as_deref().unwrap()).unwrap();
    assert_eq!(dir_state.ui_actions_handled, 1);
}
