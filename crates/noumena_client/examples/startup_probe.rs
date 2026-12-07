//! Graphical acceptance probe: capture the ordinary startup menu, then exit.
mod probe;
use bevy::prelude::*;
use noumena_client::{WindowedOptions, build_windowed_app};
use noumena_server::ServerConfig;
use std::{path::PathBuf, process::ExitCode};
#[derive(Resource)]
struct CapturePath(PathBuf);
fn capture(
    mut commands: Commands,
    mut issued: Local<bool>,
    mut saved: ResMut<probe::Saved>,
    ready: Res<probe::ReadyFrames>,
    path: Res<CapturePath>,
) {
    if saved.0.take().is_some() {
        probe::exit(&mut commands, &ready, AppExit::Success);
    } else if !*issued && ready.get() >= 3 {
        *issued = true;
        probe::capture(&mut commands, path.0.clone());
    }
}
fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: startup_probe NEW_SCREENSHOT.png");
        return ExitCode::FAILURE;
    };
    let mut app = build_windowed_app(ServerConfig::default(), WindowedOptions::default());
    probe::install(&mut app);
    app.insert_resource(CapturePath(path.into()))
        .init_resource::<probe::Saved>()
        .add_systems(Update, capture);
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
