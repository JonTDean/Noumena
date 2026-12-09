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
use noumena_client::menu::debug::DebugState;
use noumena_client::menu::settings::{
    ClientSettings, FontPairingId, HudDensity, ThemeId, UiFonts, catalog,
};
use noumena_client::menu::{MenuPlugin, MenuState, Page, SettingsTab};
use noumena_client::render::RenderPlugin;
use noumena_client::{ClientMode, LatestServerStatus, ServerMessages, build_client_app};
use noumena_server::{ServerConfig, ServerMessage};
use noumena_sim::SimSpeed;

#[test]
fn exported_themes_and_fonts_validate_cleanly() {
    let cat = catalog();
    assert_eq!(cat.schema_version, 1);
    assert_eq!(cat.default_theme, ThemeId::HearthstoneMoss);
    assert_eq!(cat.default_font_pairing, FontPairingId::CarvedSanctuary);
    assert_eq!(cat.themes.len(), 4);
    assert_eq!(cat.fonts.len(), 4);

    for id in ThemeId::ALL {
        let theme = cat.theme(id);
        assert_eq!(theme.id, id);
        for channel in [
            theme.colors.scrim,
            theme.colors.surface_hud,
            theme.colors.surface_panel,
            theme.colors.ink_primary,
            theme.colors.accent,
            theme.colors.danger,
        ] {
            assert!(channel.iter().all(|c| (0.0..=1.0).contains(c)));
        }
    }
    for id in FontPairingId::ALL {
        let font = cat.font(id);
        assert_eq!(font.id, id);
        assert!(!font.display_family.is_empty());
        assert!(!font.body_family.is_empty());
        assert!(!font.mono_family.is_empty());
    }
    let mut assets = Assets::<Font>::default();
    let ui_fonts = UiFonts::load_embedded(&mut assets);
    for id in FontPairingId::ALL {
        let set = ui_fonts.for_pairing(id);
        assert!(matches!(set.display, bevy::text::FontSource::Handle(_)));
        assert!(matches!(set.body, bevy::text::FontSource::Handle(_)));
        assert!(matches!(set.mono, bevy::text::FontSource::Handle(_)));
    }
}

#[test]
fn settings_roundtrip_and_corrupt_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let custom = ClientSettings {
        theme: ThemeId::SurveyorBlueprint,
        font_pairing: FontPairingId::ArcaneChronicle,
        ui_scale: 1.25,
        hud_density: HudDensity::Compact,
        show_cursor_inspector: false,
        show_controls_hint: false,
        pause_on_menu: true,
        pan_speed: 64.0,
        zoom_sensitivity: 1.5,
        invert_zoom: true,
        vsync: false,
        fullscreen: true,
        debug_enabled: true,
        locale: noumena_client::menu::settings::LocaleId::EsEs,
        color_vision: noumena_client::menu::settings::ColorVisionMode::Deuteranopia,
        key_bindings: noumena_client::menu::settings::KeyBindings::for_preset(
            noumena_client::menu::settings::KeyPreset::Esdf,
        ),
    };
    custom.save_to_path(&path).unwrap();
    assert_eq!(ClientSettings::load_from_path(&path), custom);

    std::fs::write(&path, "{not valid json").unwrap();
    assert_eq!(
        ClientSettings::load_from_path(&path),
        ClientSettings::default()
    );
}

#[test]
fn escape_hierarchy_pops_debug_settings_main_closed() {
    let mut menu = MenuState::default();
    menu.page = Page::Closed;
    menu.escape_step();
    assert_eq!(menu.page, Page::Main);
    menu.page = Page::Settings;
    menu.settings_tab = SettingsTab::Debug;
    menu.escape_step();
    assert_eq!(menu.page, Page::Settings);
    assert_eq!(menu.settings_tab, SettingsTab::Display);
    menu.escape_step();
    assert_eq!(menu.page, Page::Main);
    menu.escape_step();
    assert_eq!(menu.page, Page::Closed);
}

fn click_button(app: &mut App, caption: &str) {
    let world = app.world_mut();
    let mut buttons = world.query::<(Entity, &Name, &bevy::ui_widgets::Button)>();
    let (entity, _, _) = buttons
        .iter(world)
        .find(|(_, name, _)| name.as_str() == caption)
        .unwrap_or_else(|| panic!("missing button {caption:?}"));
    world.trigger(Activate { entity });
}

#[test]
fn debug_menu_buttons_update_state_and_step_local_server() {
    let config = ServerConfig {
        speed: SimSpeed::Paused,
        allow_debug_commands: true,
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

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        if app.world().resource::<LatestServerStatus>().0.is_some() {
            break;
        }
        assert!(Instant::now() < deadline, "server status never arrived");
        sleep(Duration::from_millis(5));
    }

    click_button(&mut app, "Chunk Grid");
    click_button(&mut app, "Hillshade");
    click_button(&mut app, "Fade -");
    click_button(&mut app, "Terrain");
    app.update();

    let debug = app.world().resource::<DebugState>();
    assert!(debug.show_chunk_grid);
    assert!(!debug.enable_hillshade);
    assert_eq!(debug.fade_levels, 3);
    assert!(!debug.show_terrain);

    let start_tick = app.world().resource::<LatestServerStatus>().0.unwrap().tick;
    click_button(&mut app, "Step +10");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        let tick = app.world().resource::<LatestServerStatus>().0.unwrap().tick;
        if tick >= start_tick + 10 {
            break;
        }
        let rejected = app
            .world()
            .resource::<ServerMessages>()
            .0
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(_)));
        assert!(!rejected, "Step +10 unexpectedly rejected");
        assert!(Instant::now() < deadline, "Step +10 did not advance tick");
        sleep(Duration::from_millis(5));
    }
}
