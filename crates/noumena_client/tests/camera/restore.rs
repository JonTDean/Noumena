use std::thread::sleep;
use std::time::{Duration, Instant};

use bevy::input::InputPlugin;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};
use noumena_client::camera::CameraPlugin;
use noumena_client::render::{RenderPlugin, RenderView};
use noumena_client::{ClientMode, LocalServerHandle, build_client_app};
use noumena_server::{ClientMessage, ServerConfig, build_server_app, save_world};
use noumena_world::WorldConfig;

#[test]
fn loading_restores_saved_tile_and_level_at_default_zoom() {
    let initial = ServerConfig {
        world: WorldConfig {
            width: 128,
            depth: 96,
            ..WorldConfig::with_levels(16)
        },
        ..default()
    };
    let mut client = build_client_app(ClientMode::Headless, initial);
    client.add_plugins((InputPlugin, RenderPlugin, CameraPlugin));
    let window = client
        .world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(640, 320),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    let deadline = Instant::now() + Duration::from_secs(5);
    while client.world().resource::<RenderView>().max == IVec2::ZERO {
        client.update();
        assert!(Instant::now() < deadline);
        sleep(Duration::from_millis(5));
    }
    client.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: 1.0,
        window,
        phase: TouchPhase::Moved,
    });
    client.update();
    let zoomed = client.world().resource::<RenderView>();
    assert!((zoomed.max.x - zoomed.min.x) < 40);

    let save_dir = tempfile::tempdir().unwrap();
    let save = save_dir.path().join("saved-camera.nsave");
    let config = ServerConfig {
        seed: 2026,
        world: WorldConfig {
            width: 160,
            depth: 128,
            ..WorldConfig::with_levels(32)
        },
        ..default()
    };
    let mut server = build_server_app(&config);
    save_world(server.world_mut(), &save, IVec3::new(133, 17, 7)).unwrap();
    client
        .world()
        .resource::<LocalServerHandle>()
        .send(ClientMessage::Load(save))
        .unwrap();
    let restored = wait_for_level(&mut client, 7);
    assert_eq!(restored.min, IVec2::new(113, 7));
    assert_eq!(restored.max, IVec2::new(153, 27));
}

fn wait_for_level(client: &mut App, level: i32) -> RenderView {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        client.update();
        let view = *client.world().resource::<RenderView>();
        if view.level == level {
            return view;
        }
        assert!(
            Instant::now() < deadline,
            "expected level {level}, received {}",
            view.level
        );
        sleep(Duration::from_millis(5));
    }
}
