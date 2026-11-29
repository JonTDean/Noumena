//! Graphical acceptance probe: capture the ordinary startup menu, then exit.
//! Run via tools/perf/scripts/client_startup.py after building this example in release mode.
use bevy::prelude::*;
use bevy::render::render_resource::{CachedPipelineState, PipelineCache};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::render::{Render, RenderApp, RenderSystems};
use noumena_client::{WindowedOptions, build_windowed_app};
use noumena_server::ServerConfig;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::{path::PathBuf, process::ExitCode};

#[derive(Resource)]
struct CapturePath(PathBuf);

// Count completed render frames only while every queued pipeline has finished.
// Exiting during async compilation can race the graphics driver's process teardown.
#[derive(Resource, Clone, Default)]
struct ReadyFrames(Arc<AtomicU64>);

#[derive(Resource)]
struct Captured {
    after: u64,
    exit: AppExit,
}

fn pipeline_ready(cache: Res<PipelineCache>, ready: Res<ReadyFrames>) {
    if cache.pipelines().next().is_some()
        && cache.waiting_pipelines().next().is_none()
        && cache
            .pipelines()
            .all(|p| matches!(p.state, CachedPipelineState::Ok(_)))
    {
        ready.0.fetch_add(1, Ordering::Release);
    } else {
        ready.0.store(0, Ordering::Release);
    }
}

fn finish(
    captured: Option<Res<Captured>>,
    ready: Res<ReadyFrames>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(captured) = captured
        && ready.0.load(Ordering::Acquire) >= captured.after + 2
    {
        exit.write(captured.exit.clone());
    }
}

fn capture(
    mut commands: Commands,
    mut issued: Local<bool>,
    ready: Res<ReadyFrames>,
    path: Res<CapturePath>,
) {
    if *issued || ready.0.load(Ordering::Acquire) < 3 {
        return;
    }
    *issued = true;
    let path = path.0.clone();
    commands.spawn(Screenshot::primary_window()).observe(
        move |event: On<ScreenshotCaptured>, ready: Res<ReadyFrames>, mut commands: Commands| {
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
            let exit = match saved {
                Ok(()) => AppExit::Success,
                Err(error) => {
                    eprintln!("startup capture failed: {error}");
                    AppExit::error()
                }
            };
            commands.insert_resource(Captured {
                after: ready.0.load(Ordering::Acquire),
                exit,
            });
        },
    );
}

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: startup_probe NEW_SCREENSHOT.png");
        return ExitCode::FAILURE;
    };
    let mut app = build_windowed_app(ServerConfig::default(), WindowedOptions::default());
    let ready = ReadyFrames::default();
    app.sub_app_mut(RenderApp)
        .insert_resource(ready.clone())
        .add_systems(Render, pipeline_ready.after(RenderSystems::Render));
    app.insert_resource(ready)
        .insert_resource(CapturePath(path.into()))
        .add_systems(Update, (capture, finish));
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
