use std::collections::HashSet;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;
use bevy::input::InputPlugin;
use bevy::input_focus::pointer_focus::PointerFocusPlugin;
use bevy::input_focus::{InputDispatchPlugin, InputFocusPlugin};
use bevy::picking::events::PointerRelease;
use bevy::prelude::*;
use bevy::text::TextPlugin;
use bevy::ui_widgets::{Activate, TextInputPlugin};
use bevy::window::WindowPlugin;
use noumena_client::menu::{
    AppPhase, MenuPlugin, MenuState, NewWorldDraft, Page, SettingsTab, TitleState, TitleView,
    WorldDepth, WorldScale, pick_random_vista,
};
use noumena_client::render::RenderPlugin;
use noumena_client::{ClientMode, build_client_app};
use noumena_server::ServerConfig;
use noumena_world::WorldConfig;

fn click_btn(app: &mut App, caption: &str) {
    let world = app.world_mut();
    let mut buttons = world.query::<(Entity, &Name, &bevy::ui_widgets::Button)>();
    let (entity, _, _) = buttons
        .iter(world)
        .find(|(_, name, _)| name.as_str() == caption)
        .unwrap_or_else(|| panic!("missing button {caption:?}"));
    world.trigger(Activate { entity });
}

#[test]
fn diorama_vista_sampler_finds_valid_surface_coords_and_varied_biomes() {
    let cfg = WorldConfig::default();
    let mut kinds = HashSet::new();
    for nonce in 0..24_u64 {
        let vista = pick_random_vista(1000 + nonce * 97, &cfg, nonce);
        assert!((0..cfg.width as i32).contains(&vista.pos.x));
        assert!((0..cfg.depth as i32).contains(&vista.pos.y));
        assert!((1..cfg.levels as i32).contains(&vista.pos.z));
        assert!(vista.drift.length() > 0.1);
        kinds.insert(vista.kind.name());
    }
    assert!(
        kinds.len() >= 3,
        "expected varied diorama biomes, got {kinds:?}"
    );
}

#[test]
fn new_world_draft_presets_all_validate() {
    for scale in [
        WorldScale::Pocket,
        WorldScale::Valley,
        WorldScale::Continent,
    ] {
        for depth in [WorldDepth::Shallow, WorldDepth::Standard, WorldDepth::Deep] {
            let draft = NewWorldDraft {
                scale,
                depth,
                ..default()
            };
            assert!(draft.world_config().validate().is_ok());
        }
    }
}

#[test]
fn title_escape_and_return_to_title_userflows() {
    let mut title = TitleState::for_phase(AppPhase::Title);
    let mut menu = MenuState::default();
    menu.page = Page::Closed;

    // Opening NewWorld then Esc returns to Home without closing Title.
    title.view = TitleView::NewWorld;
    menu.escape_with_title(&mut title);
    assert_eq!(title.phase, AppPhase::Title);
    assert_eq!(title.view, TitleView::Home);

    // Opening Settings -> Debug then Esc steps Debug -> Display -> Home.
    menu.page = Page::Settings;
    menu.settings_tab = SettingsTab::Debug;
    menu.escape_with_title(&mut title);
    assert_eq!(menu.page, Page::Settings);
    assert_eq!(menu.settings_tab, SettingsTab::Display);
    menu.escape_with_title(&mut title);
    assert_eq!(menu.page, Page::Closed);
    assert_eq!(title.phase, AppPhase::Title);
}

#[test]
fn title_screen_enter_and_return_to_title_work_in_headless_app() {
    let config = ServerConfig {
        allow_debug_commands: true,
        world: WorldConfig {
            width: 64,
            depth: 64,
            ..default()
        },
        ..default()
    };
    let mut app = build_client_app(ClientMode::Headless, config);
    app.insert_resource(TitleState::for_phase(AppPhase::Title));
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

    app.update();
    assert!(app.world().resource::<TitleState>().is_title());

    // Enter This World transitions directly to InGame.
    click_btn(&mut app, "Enter This World");
    app.update();
    assert_eq!(app.world().resource::<TitleState>().phase, AppPhase::InGame);

    // Return to Title brings player back to Start Screen Home.
    click_btn(&mut app, "Return to Title");
    app.update();
    assert!(app.world().resource::<TitleState>().is_title());
    assert_eq!(app.world().resource::<TitleState>().view, TitleView::Home);

    // New World wizard -> Generate & Enter World transitions back to InGame.
    click_btn(&mut app, "New World");
    click_btn(&mut app, "Weave Word");
    click_btn(&mut app, "512x512");
    click_btn(&mut app, "32 Z");
    click_btn(&mut app, "Generate & Enter World");

    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        app.update();
        if app.world().resource::<TitleState>().phase == AppPhase::InGame {
            break;
        }
        assert!(Instant::now() < deadline, "New World did not enter InGame");
        sleep(Duration::from_millis(5));
    }
}
