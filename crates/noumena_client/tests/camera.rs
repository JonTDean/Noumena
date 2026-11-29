#[path = "camera/restore.rs"]
mod restore;

use bevy::prelude::*;
use noumena_client::camera::view::{clamp_level, clamp_zoom, view_region};
use noumena_client::menu::actions::{save_path, seed_from_text};

#[test]
fn view_region_scales_with_zoom() {
    let center = Vec2::new(32.0, 64.0);
    let window = Vec2::new(640.0, 320.0);
    assert_eq!(
        view_region(center, 1.0, window, 5, 0),
        (IVec3::new(12, 54, 5), IVec3::new(52, 74, 6))
    );
    assert_eq!(
        view_region(center, 2.0, window, 5, 0),
        (IVec3::new(-8, 44, 5), IVec3::new(72, 84, 6))
    );
}

#[test]
fn view_region_includes_levels_below() {
    let window = Vec2::splat(16.0);
    let center = Vec2::new(0.25, 0.75);
    assert_eq!(
        view_region(center, 1.0, window, 6, 4),
        (IVec3::new(-1, 0, 2), IVec3::new(1, 2, 7))
    );
    assert_eq!(view_region(center, 1.0, window, 1, 4).0.z, 0);
}

#[test]
fn level_clamped_to_world() {
    assert_eq!(clamp_level(-1, 16), 0);
    assert_eq!(clamp_level(3, 16), 3);
    assert_eq!(clamp_level(64, 16), 15);
}

#[test]
fn zoom_clamped() {
    assert_eq!(clamp_zoom(0.01), 0.25);
    assert_eq!(clamp_zoom(1.5), 1.5);
    assert_eq!(clamp_zoom(20.0), 4.0);
}

#[test]
fn seed_text_hashes_stably() {
    assert_eq!(seed_from_text(" 42 "), 42);
    assert_eq!(seed_from_text("noumena"), seed_from_text("noumena"));
    assert_ne!(seed_from_text("noumena"), seed_from_text("another world"));
}

#[test]
fn save_path_under_project_data_dir() {
    let path = save_path("colony").unwrap();
    let project = directories::ProjectDirs::from("org", "Noumena", "noumena").unwrap();
    assert_eq!(path, project.data_dir().join("saves").join("colony.nsave"));
    assert_eq!(save_path("colony.nsave").unwrap(), path);
}

#[test]
fn save_path_rejects_traversal_and_absolute_paths() {
    for name in [
        "",
        ".",
        "..",
        "../colony",
        "/tmp/colony",
        "a/b",
        "a\\b",
        "C:colony",
        "bad\nname",
    ] {
        assert!(save_path(name).is_err(), "accepted {name:?}");
    }
}

#[test]
fn cli_exposes_benchmark_and_keeps_breach_dev_only() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_noumena-client"))
        .arg("--help")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    for flag in [
        "--seed",
        "--bench-view",
        "--bench-out",
        "--bench-screenshot",
    ] {
        assert!(help.contains(flag), "{flag} missing from {help}");
    }
    assert_eq!(help.contains("--breach"), cfg!(feature = "dev"));
}

#[test]
fn startup_subscribes_to_default_view_and_resends_it_on_reset() {
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use bevy::input::InputPlugin;
    use bevy::window::{PrimaryWindow, WindowResolution};
    use noumena_client::camera::CameraPlugin;
    use noumena_client::render::slices::SliceStore;
    use noumena_client::render::{RenderPlugin, RenderView};
    use noumena_client::{ClientMode, HudPlugin, LocalServerHandle, build_client_app};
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
    loop {
        app.update();
        let store = app.world().resource::<SliceStore>();
        if store.tiles(ChunkCoord(IVec3::new(62, 63, 2)), 36).is_some() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "initial view did not stream from the server"
        );
        sleep(Duration::from_millis(5));
    }
    let view = *app.world().resource::<RenderView>();
    assert_eq!(
        (view.min, view.max, view.level),
        (IVec2::new(1988, 2030), IVec2::new(2108, 2098), 40)
    );

    let world = app.world_mut();
    let hud = world.query::<&Text>().single(world).unwrap();
    assert!(
        hud.0.contains(" | 1x | level 40 | seed 0"),
        "HUD: {}",
        hud.0
    );

    // A new world at the same camera bounds must still send a new subscription.
    app.world()
        .resource::<LocalServerHandle>()
        .send(ClientMessage::NewWorld {
            seed: 23,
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
                noumena_server::ServerMessage::WorldReset { seed: 23, .. }
            )
        });
        let store = app.world().resource::<SliceStore>();
        if reset && store.tiles(ChunkCoord(IVec3::new(62, 63, 2)), 36).is_some() {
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

#[test]
fn benchmark_cli_rejects_invalid_requests_without_opening_a_window() {
    for (args, expected) in [
        (vec!["--bench-view", "0"], "0"),
        (vec!["--bench-out", "result.json"], "--bench-view"),
        (vec!["--bench-screenshot", "view.png"], "--bench-view"),
        (
            vec![
                "--bench-view",
                "1",
                "--bench-out",
                "same",
                "--bench-screenshot",
                "same",
            ],
            "different paths",
        ),
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_noumena-client"))
            .args(args)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
}
