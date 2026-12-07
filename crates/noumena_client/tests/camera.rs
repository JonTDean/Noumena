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

#[path = "camera/habitat.rs"]
mod habitat;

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
