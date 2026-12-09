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
    AppPhase, ArchitectTab, CharterFocus, CommandHudState, ControlMode, MenuPlugin, NewGameStep,
    PREVIEW_SIZE, PlayOrigin, SessionCharter, TitleState, generate_roster, pick_embark_site,
    render_continent_rgba,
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
fn continent_embark_site_and_preview_rgba_validate() {
    let cfg = WorldConfig::default();
    let site = pick_embark_site(42, &cfg, 3);
    assert!((0..cfg.width as i32).contains(&site.pos.x));
    assert!((0..cfg.depth as i32).contains(&site.pos.y));
    assert!((1..cfg.levels as i32).contains(&site.pos.z));
    let rgba = render_continent_rgba(42, &cfg, Some(site), [127, 166, 116, 255]);
    assert_eq!(rgba.len(), (PREVIEW_SIZE * PREVIEW_SIZE * 4) as usize);
    assert!(rgba.as_chunks::<4>().0.contains(&[127, 166, 116, 255]));
}

#[test]
fn roster_generation_covers_lone_founder_colony_and_survey() {
    let hero = generate_roster(
        PlayOrigin::LoneFounder,
        CharterFocus::SettlersVanguard,
        "hearthstone",
        0,
    );
    assert_eq!(hero.len(), 1);
    assert!(hero[0].is_hero);

    let colony = generate_roster(
        PlayOrigin::ColonyCharter,
        CharterFocus::AutomatedOutpost,
        "hearthstone",
        0,
    );
    assert_eq!(colony.len(), 5);
    assert_eq!(colony.iter().filter(|u| u.is_hero).count(), 1);

    let survey = generate_roster(
        PlayOrigin::WorldSurvey,
        CharterFocus::DeepDelvers,
        "hearthstone",
        0,
    );
    assert!(survey.is_empty());
}

#[test]
fn new_game_wizard_embark_and_dual_mode_hud_switching() {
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
    click_btn(&mut app, "New World");
    app.update();
    assert_eq!(
        app.world().resource::<SessionCharter>().step,
        NewGameStep::Origin
    );

    // Pick Colony Charter (Deep Delvers = 3), walk through World & Site -> Roster -> Manifest -> Embark.
    click_btn(&mut app, "Colony Charter");
    click_btn(&mut app, "Deep Delvers (3)");
    click_btn(&mut app, "Next Step");
    app.update();
    assert_eq!(
        app.world().resource::<SessionCharter>().step,
        NewGameStep::WorldSite
    );

    click_btn(&mut app, "512x512");
    click_btn(&mut app, "32 Z");
    click_btn(&mut app, "Cycle Embark Site");
    click_btn(&mut app, "Next Step");
    app.update();
    assert_eq!(
        app.world().resource::<SessionCharter>().step,
        NewGameStep::Roster
    );
    assert_eq!(app.world().resource::<SessionCharter>().roster.len(), 3);

    click_btn(&mut app, "Next Founder");
    let before_race = app.world().resource::<SessionCharter>().roster[1]
        .appearance
        .race;
    click_btn(&mut app, "Race >");
    click_btn(&mut app, "Action >");
    click_btn(&mut app, "Designate Hero");
    app.update();
    assert_ne!(
        app.world().resource::<SessionCharter>().roster[1]
            .appearance
            .race,
        before_race,
        "Race > button must customize founder appearance live"
    );
    click_btn(&mut app, "Next Step");
    app.update();
    assert_eq!(
        app.world().resource::<SessionCharter>().step,
        NewGameStep::Manifest
    );

    click_btn(&mut app, "Generate & Enter World");
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        app.update();
        if app.world().resource::<TitleState>().phase == AppPhase::InGame {
            break;
        }
        assert!(Instant::now() < deadline, "Embark did not reach InGame");
        sleep(Duration::from_millis(5));
    }

    // Colony Charter starts in Colony Mode (WC3 x RimWorld).
    assert_eq!(
        app.world().resource::<SessionCharter>().control_mode,
        ControlMode::Colony
    );
    click_btn(&mut app, "Orders");
    click_btn(&mut app, "[M] Move");
    app.update();
    assert_eq!(
        app.world().resource::<CommandHudState>().architect_tab,
        Some(ArchitectTab::Orders)
    );
    assert_eq!(
        app.world().resource::<CommandHudState>().active_command,
        Some(0)
    );

    // Toggle seamlessly into Avatar Mode (Factorio Toolbelt with Track/Wall/Bench picture buttons).
    click_btn(&mut app, "Switch Mode (Tab)");
    app.update();
    assert_eq!(
        app.world().resource::<SessionCharter>().control_mode,
        ControlMode::Avatar
    );
    click_btn(&mut app, "5 Track");
    click_btn(&mut app, "Craft [E]");
    click_btn(&mut app, "Cut Stone (2 St)");
    app.update();
    assert_eq!(app.world().resource::<CommandHudState>().active_tool, 4);
}
