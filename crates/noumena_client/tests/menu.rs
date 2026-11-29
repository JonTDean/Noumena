use std::thread::sleep;
use std::time::{Duration, Instant};

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use noumena_client::menu::MenuPlugin;
use noumena_client::render::RenderPlugin;
use noumena_client::{ClientMode, ServerMessages, build_client_app};
use noumena_server::{ServerConfig, ServerMessage};

fn setup() -> App {
    let config = ServerConfig {
        world: noumena_world::WorldConfig {
            width: 64,
            depth: 64,
            ..default()
        },
        ..default()
    };
    let mut app = build_client_app(ClientMode::Headless, config);
    app.add_plugins((InputPlugin, RenderPlugin, MenuPlugin));
    wait_for_reset(&mut app, 0);
    app
}

fn wait_for(app: &mut App, description: &str, matched: impl Fn(&ServerMessage) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        if app
            .world()
            .resource::<ServerMessages>()
            .0
            .iter()
            .any(&matched)
        {
            return;
        }
        assert!(Instant::now() < deadline, "no message for {description}");
        sleep(Duration::from_millis(5));
    }
}

fn wait_for_reset(app: &mut App, seed: u64) {
    wait_for(
        app,
        &format!("world seed {seed}"),
        |message| matches!(message, ServerMessage::WorldReset { seed: actual, .. } if *actual == seed),
    );
}

fn edit(app: &mut App, field: &str, value: &str) {
    let world = app.world_mut();
    let mut inputs = world.query::<(&Name, &mut EditableText)>();
    let (_, mut text) = inputs
        .iter_mut(world)
        .find(|(name, _)| name.as_str() == field)
        .unwrap();
    text.editor_mut().set_text(value);
}

fn click(app: &mut App, caption: &str) {
    let world = app.world_mut();
    let mut buttons = world.query::<(Entity, &Name, &bevy::ui_widgets::Button)>();
    let (entity, _, _) = buttons
        .iter(world)
        .find(|(_, name, _)| name.as_str() == caption)
        .unwrap();
    world.trigger(Activate { entity });
}

#[test]
fn pressing_new_world_submits_the_edited_seed() {
    let mut app = setup();
    edit(&mut app, "World seed", "2048");
    click(&mut app, "New world");
    wait_for_reset(&mut app, 2048);
}

#[cfg(target_os = "linux")]
#[test]
fn save_and_load_buttons_restore_world_from_project_directory() {
    const CHILD: &str = "NOUMENA_TEST_MENU_CHILD";
    if std::env::var_os(CHILD).is_none() {
        // Run with an isolated XDG data directory without changing the test process environment.
        let data = tempfile::tempdir().unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "save_and_load_buttons_restore_world_from_project_directory",
            ])
            .env(CHILD, "1")
            .env("XDG_DATA_HOME", data.path())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert!(data.path().join("noumena/saves/roundtrip.nsave").is_file());
        return;
    }

    let mut app = setup();
    edit(&mut app, "Save name", "roundtrip");
    click(&mut app, "Save");
    wait_for(&mut app, "save result", |message| {
        matches!(message, ServerMessage::SaveResult(Ok(())))
    });

    let save = noumena_client::menu::actions::save_path("roundtrip").unwrap();
    std::os::unix::fs::symlink(&save, save.with_file_name("a-linked-save.nsave")).unwrap();
    edit(&mut app, "World seed", "9");
    click(&mut app, "New world");
    wait_for_reset(&mut app, 9);

    click(&mut app, "Menu (Esc)");
    click(&mut app, "Load");
    click(&mut app, "Load selected");
    wait_for_reset(&mut app, 0);
}
