use bevy::prelude::*;
use bevy::render::render_resource::{CachedPipelineState, PipelineCache};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::render::{Render, RenderApp, RenderSystems};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
// Count completed render frames only while every queued pipeline has finished.
// Exiting during async compilation can race the graphics driver's process teardown.
#[derive(Resource, Clone, Default)]
pub struct ReadyFrames(Arc<AtomicU64>);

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

impl ReadyFrames {
    pub fn get(&self) -> u64 {
        self.0.load(Ordering::Acquire)
    }
}
pub fn install(app: &mut App) {
    let ready = ReadyFrames::default();
    app.sub_app_mut(RenderApp)
        .insert_resource(ready.clone())
        .add_systems(Render, pipeline_ready.after(RenderSystems::Render));
    app.insert_resource(ready).add_systems(Update, finish);
}
pub fn exit(commands: &mut Commands, ready: &ReadyFrames, exit: AppExit) {
    commands.insert_resource(Captured {
        after: ready.get(),
        exit,
    });
}

#[derive(Resource, Default)]
pub struct Saved(pub Option<PathBuf>);

pub fn capture(commands: &mut Commands, path: PathBuf) {
    commands.spawn(Screenshot::primary_window()).observe(
        move |event: On<ScreenshotCaptured>, ready: Res<ReadyFrames>, mut commands: Commands| {
            let result = event
                .image
                .clone()
                .try_into_dynamic()
                .map_err(|e| e.to_string())
                .and_then(|image| image.to_rgb8().save(&path).map_err(|e| e.to_string()));
            match result {
                Ok(()) => commands.insert_resource(Saved(Some(path.clone()))),
                Err(e) => {
                    eprintln!("capture {}: {e}", path.display());
                    exit(&mut commands, &ready, AppExit::error());
                }
            }
        },
    );
}
