use bevy::prelude::*;
use noumena_client::camera::view::view_region;

#[test]
fn startup_subscribes_to_fresh_focus_and_resends_it_on_reset() {
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use bevy::input::InputPlugin;
    use bevy::window::{PrimaryWindow, WindowResolution};
    use noumena_client::camera::CameraPlugin;
    use noumena_client::render::slices::SliceStore;
    use noumena_client::render::{RenderPlugin, RenderView};
    use noumena_client::{
        ClientMode, HudPlugin, LatestServerStatus, LocalServerHandle, build_client_app,
    };
    use noumena_server::{ClientMessage, ServerConfig};
    use noumena_world::ChunkCoord;

    let mut app = build_client_app(ClientMode::Headless, ServerConfig::default());
    app.add_plugins((InputPlugin, RenderPlugin, CameraPlugin, HudPlugin));
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(1920, 1080),
            ..default()
        },
        PrimaryWindow,
    ));
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut focus = None;
    let focus = loop {
        app.update();
        for m in &app.world().resource::<noumena_client::ServerMessages>().0 {
            if let noumena_server::ServerMessage::WorldReset { view, .. } = m {
                focus = *view;
            }
        }
        if let Some(at) = focus
            && app.world().resource::<LatestServerStatus>().0.is_some()
            && app
                .world()
                .resource::<SliceStore>()
                .tiles(ChunkCoord::of(at), at.z)
                .is_some()
        {
            break at;
        }
        assert!(Instant::now() < deadline, "fresh habitat did not stream");
        sleep(Duration::from_millis(5));
    };
    let view = *app.world().resource::<RenderView>();
    assert_eq!(view.level, focus.z);
    let (min, max) = view_region(
        focus.xy().as_vec2(),
        1.0,
        Vec2::new(1920., 1080.),
        focus.z,
        4,
    );
    assert_eq!((view.min, view.max), (min.xy(), max.xy()));

    let world = app.world_mut();
    let hud = world.query::<&Text>().single(world).unwrap();
    assert!(
        hud.0
            .contains(&format!(" | 1x | level {} | seed 0", focus.z)),
        "HUD: {}",
        hud.0
    );

    assert!(
        hud.0
            .lines()
            .nth(1)
            .is_some_and(|line| line.contains(" plants | ") && line.ends_with(" animals")),
        "{}",
        hud.0
    );

    // A new world at the same camera bounds must still send a new subscription.
    app.world()
        .resource::<LocalServerHandle>()
        .send(ClientMessage::NewWorld {
            seed: 0,
            config: ServerConfig::default().world,
        })
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut reset = false;
    loop {
        app.update();
        let messages = &app.world().resource::<noumena_client::ServerMessages>().0;
        reset |= messages.iter().any(|message| {
            matches!(
                message,
                noumena_server::ServerMessage::WorldReset { seed: 0, .. }
            )
        });
        let store = app.world().resource::<SliceStore>();
        if reset && store.tiles(ChunkCoord::of(focus), focus.z).is_some() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "equal-bounds reset did not resubscribe"
        );
        sleep(Duration::from_millis(5));
    }
    assert_eq!(*app.world().resource::<RenderView>(), view);
}
