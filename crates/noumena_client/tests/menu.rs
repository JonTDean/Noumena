use std::thread::sleep;
use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;
use bevy::camera::NormalizedRenderTarget;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKeyCode};
use bevy::input::{ButtonState, InputPlugin};
use bevy::input_focus::pointer_focus::PointerFocusPlugin;
use bevy::input_focus::{InputDispatchPlugin, InputFocusPlugin};
use bevy::picking::backend::HitData;
use bevy::picking::events::{Pointer, PointerPress, PointerRelease};
use bevy::picking::pointer::{Location, PointerButton, PointerId};
use bevy::prelude::*;
use bevy::text::{EditableText, TextPlugin};
use bevy::ui_widgets::{Activate, TextInputPlugin};
use bevy::window::{PrimaryWindow, WindowPlugin, WindowRef};
use noumena_client::menu::MenuPlugin;
use noumena_client::render::RenderPlugin;
use noumena_client::{ClientMode, ServerMessages, build_client_app};
use noumena_server::{ServerConfig, ServerMessage};

#[path = "menu/new_game_command.rs"]
mod new_game_command;
#[path = "menu/settings_debug.rs"]
mod settings_debug;
#[path = "menu/title_flows.rs"]
mod title_flows;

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
    app.add_plugins((
        InputPlugin,
        InputFocusPlugin,
        InputDispatchPlugin,
        PointerFocusPlugin,
        WindowPlugin::default(),
        AssetPlugin::default(),
        TextPlugin,
        TextInputPlugin,
        RenderPlugin,
        MenuPlugin,
    ))
    .add_message::<PointerRelease>()
    .init_resource::<UiScale>()
    .init_resource::<bevy::picking::events::PointerState>();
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

fn type_in_field(app: &mut App, field: &str, value: &str) {
    let world = app.world_mut();
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .unwrap();
    let mut inputs = world.query_filtered::<(Entity, &Name), With<EditableText>>();
    let (entity, _) = inputs
        .iter(world)
        .find(|(_, name)| name.as_str() == field)
        .unwrap();
    world.trigger(PointerPress {
        entity,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::Window(
                    WindowRef::Entity(window).normalize(None).unwrap(),
                ),
                position: Vec2::splat(20.0),
            },
        ),
        button: PointerButton::Primary,
        hit: HitData::new(window, 0.0, None, None),
        count: 1,
    });
    for character in value.chars() {
        let text = character.to_string();
        world.write_message(KeyboardInput {
            key_code: KeyCode::Unidentified(NativeKeyCode::Unidentified),
            logical_key: Key::Character(text.as_str().into()),
            text: Some(text.as_str().into()),
            state: ButtonState::Pressed,
            repeat: false,
            window,
        });
    }
    app.update();
    assert_eq!(
        app.world()
            .resource::<bevy::input_focus::InputFocus>()
            .get(),
        Some(entity),
        "pointer press did not focus {field}"
    );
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
    type_in_field(&mut app, "World seed", "2048");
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
        assert!(
            data.path()
                .join("noumena/saves/colony-roundtrip.nsave")
                .is_file()
        );
        return;
    }

    let mut app = setup();
    type_in_field(&mut app, "Save name", "-roundtrip");
    click(&mut app, "Save");
    wait_for(&mut app, "save result", |message| {
        matches!(message, ServerMessage::SaveResult(Ok(())))
    });

    let save = noumena_client::menu::actions::save_path("colony-roundtrip").unwrap();
    std::os::unix::fs::symlink(&save, save.with_file_name("a-linked-save.nsave")).unwrap();
    type_in_field(&mut app, "World seed", "9");
    click(&mut app, "New world");
    wait_for_reset(&mut app, 9);

    click(&mut app, "Menu (Esc)");
    click(&mut app, "Load");
    click(&mut app, "Load selected");
    wait_for_reset(&mut app, 0);
}
