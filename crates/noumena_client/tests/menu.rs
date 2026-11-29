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
    await_seed(&mut app, 0);
    app
}

fn await_seed(app: &mut App, seed: u64) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        if app
            .world()
            .resource::<ServerMessages>()
            .0
            .iter()
            .any(|message| {
                matches!(
                    message, ServerMessage::WorldReset { seed: actual, .. } if *actual == seed
                )
            })
        {
            return;
        }
        assert!(Instant::now() < deadline, "no reset for seed {seed}");
        sleep(Duration::from_millis(5));
    }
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
    await_seed(&mut app, 2048);
}
