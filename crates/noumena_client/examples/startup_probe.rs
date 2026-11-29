//! Graphical acceptance probe: capture the ordinary startup menu, then exit.
//! Run via tools/perf/scripts/client_startup.py after building this example in release mode.
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use noumena_client::{WindowedOptions, build_windowed_app};
use noumena_server::ServerConfig;
use std::{path::PathBuf, process::ExitCode};

#[derive(Resource)]
struct CapturePath(PathBuf);

fn capture(mut commands: Commands, mut frames: Local<u8>, path: Res<CapturePath>) {
    *frames = frames.saturating_add(1);
    if *frames != 8 {
        return;
    }
    let path = path.0.clone();
    commands.spawn(Screenshot::primary_window()).observe(
        move |event: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
            let saved = event
                .image
                .clone()
                .try_into_dynamic()
                .map_err(|error| error.to_string())
                .and_then(|image| {
                    image
                        .to_rgb8()
                        .save(&path)
                        .map_err(|error| error.to_string())
                });
            match saved {
                Ok(()) => {
                    exit.write(AppExit::Success);
                }
                Err(error) => {
                    eprintln!("startup capture failed: {error}");
                    exit.write(AppExit::error());
                }
            }
        },
    );
}

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: startup_probe NEW_SCREENSHOT.png");
        return ExitCode::FAILURE;
    };
    let mut app = build_windowed_app(ServerConfig::default(), WindowedOptions::default());
    app.insert_resource(CapturePath(path.into()))
        .add_systems(Update, capture);
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
