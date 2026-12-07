use bevy::input::InputPlugin;
use bevy::window::{PrimaryWindow, WindowResolution};
use noumena_server::{ServerConfig, ServerMessage};
use noumena_world::{WorldConfig, base_materials};

use super::*;
use crate::ServerMessages;
use crate::camera::CameraPlugin;
use crate::render::{RenderPlugin, RenderView};
use crate::{ClientMode, build_client_app};

fn setup() -> App {
    let world = WorldConfig {
        width: 128,
        depth: 96,
        ..WorldConfig::with_levels(16)
    };
    let config = ServerConfig { world, ..default() };
    let mut app = build_client_app(ClientMode::Headless, config);
    // Deliver one protocol batch per update, with the standard renderer, camera and menu systems.
    app.configure_sets(Update, crate::LocalServerDrain.run_if(|| false))
        .add_plugins((InputPlugin, RenderPlugin, CameraPlugin, MenuPlugin));
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(640, 320),
            ..default()
        },
        PrimaryWindow,
    ));
    app
}

fn deliver(app: &mut App, messages: Vec<ServerMessage>) {
    app.world_mut().resource_mut::<ServerMessages>().0 = messages;
    app.update();
}

fn reset(view: IVec3, accepted: bool) -> ServerMessage {
    let config = WorldConfig {
        width: 128,
        depth: 96,
        ..WorldConfig::with_levels(16)
    };
    let materials = if accepted {
        base_materials().into_iter().map(|def| def.id).collect()
    } else {
        vec!["noumena.test:missing".into()]
    };
    ServerMessage::WorldReset {
        content: noumena_sim::base_packages(&[]).unwrap().content_identity(),
        seed: 27,
        config,
        materials,
        view: Some(view),
    }
}

fn set_load_pending(app: &mut App) {
    let mut menu = app.world_mut().resource_mut::<MenuState>();
    menu.page = Page::Load;
    menu.pending = Some(Pending::Load {
        reset_accepted: false,
    });
}

fn camera(app: &mut App) -> (RenderView, Vec2) {
    let world = app.world_mut();
    let transform = world
        .query_filtered::<&Transform, With<Camera2d>>()
        .single(world)
        .unwrap();
    (*world.resource::<RenderView>(), transform.translation.xy())
}

fn finish_load(app: &mut App) {
    deliver(
        app,
        vec![
            ServerMessage::LoadProgress {
                loaded: 3,
                total: 100,
            },
            ServerMessage::LoadResult(Ok(())),
        ],
    );
}

#[test]
fn accepted_load_reset_survives_until_success_on_a_later_frame() {
    let mut app = setup();
    deliver(&mut app, vec![reset(IVec3::new(50, 58, 10), true)]);
    set_load_pending(&mut app);

    deliver(&mut app, vec![reset(IVec3::new(80, 21, 7), true)]);
    let restored = camera(&mut app);
    assert_eq!(restored.0.level, 7);
    assert_eq!(restored.1, Vec2::new(80.0, -21.0));
    assert!(app.world().resource::<MenuState>().page == Page::Load);

    finish_load(&mut app);
    let menu = app.world().resource::<MenuState>();
    assert!(
        menu.page == Page::Closed,
        "menu stayed open: {}",
        menu.notice
    );
    assert_eq!(
        menu.notice,
        "Loaded. Read 3 of 100 indexed chunks. More load as needed."
    );
    assert_eq!(camera(&mut app), restored);
}

#[test]
fn rejected_load_reset_does_not_reuse_an_earlier_accepted_world() {
    let mut app = setup();
    let saved = IVec3::new(80, 21, 7);
    deliver(&mut app, vec![reset(saved, true)]);
    let previous_view = camera(&mut app);
    set_load_pending(&mut app);

    deliver(&mut app, vec![reset(saved, false)]);
    finish_load(&mut app);
    let menu = app.world().resource::<MenuState>();
    assert!(menu.page == Page::Load);
    assert_eq!(
        menu.notice,
        "The save's materials could not be displayed. Select another save."
    );
    assert_eq!(camera(&mut app), previous_view);
}
