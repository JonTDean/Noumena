//! Measure frames presented by the default windowed view once all its slices are ready.

mod capture;
mod result;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::render::view::ExtractedWindow;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::window::{PresentMode, PrimaryWindow, WindowResolution};
use bevy::winit::WinitSettings;
use noumena_server::ServerMessage;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};

use super::CameraState;
use crate::ServerMessages;
use crate::render::{RenderUpdate, slices::SliceStore};
use capture::Capture;
use result::write_result;

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const READY_TIMEOUT: Duration = Duration::from_secs(60);
const WARMUP_TIME: Duration = Duration::from_millis(500);
const WARMUP_FRAMES: u64 = 30;

#[derive(Resource)]
pub struct ViewBenchmark {
    pub duration: Duration,
    pub output: Option<PathBuf>,
    pub screenshot: Option<PathBuf>,
}

#[derive(Clone, Default, Resource)]
struct PresentedFrames(Arc<AtomicU64>);

#[derive(Clone, Copy)]
struct Sample {
    at: Instant,
    frames: u64,
}

#[derive(Resource)]
struct Run {
    frames: PresentedFrames,
    capture: Capture,
    waiting_since: Option<Instant>,
    warmup: Option<Sample>,
    measurement: Option<Sample>,
    done: bool,
}

pub(crate) fn configure_window(window: &mut Window) {
    window.resolution = WindowResolution::new(WIDTH, HEIGHT).with_scale_factor_override(1.0);
    window.resizable = false;
    window.decorations = false;
    window.present_mode = PresentMode::AutoNoVsync;
}

pub(crate) fn install(app: &mut App, benchmark: ViewBenchmark) {
    let frames = PresentedFrames::default();
    app.sub_app_mut(RenderApp)
        .insert_resource(frames.clone())
        .add_systems(Render, count_presented.after(RenderSystems::Render));
    app.insert_resource(WinitSettings::continuous())
        .insert_resource(Run {
            frames,
            capture: Capture::new(benchmark.screenshot.clone()),
            waiting_since: None,
            warmup: None,
            measurement: None,
            done: false,
        })
        .insert_resource(benchmark)
        .add_systems(Update, measure.after(RenderUpdate));
}

fn count_presented(
    window: Single<&ExtractedWindow, With<PrimaryWindow>>,
    frames: Res<PresentedFrames>,
) {
    // The renderer takes the acquired surface texture when it presents the frame.
    if window.swap_chain_texture_view.is_some() && window.swap_chain_texture.is_none() {
        frames.0.fetch_add(1, Ordering::Relaxed);
    }
}

fn measure(
    request: Res<ViewBenchmark>,
    state: Res<CameraState>,
    messages: Res<ServerMessages>,
    slices: Res<SliceStore>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut run: ResMut<Run>,
    mut commands: Commands,
) {
    if run.done {
        return;
    }
    let current = Sample {
        at: Instant::now(),
        frames: run.frames.0.load(Ordering::Relaxed),
    };
    if let Some(error) = messages.0.iter().find_map(|message| match message {
        ServerMessage::CommandRejected(error) => Some(error),
        _ => None,
    }) {
        finish(&mut run, &mut commands, Err(error.to_owned()));
        return;
    }
    let waiting_since = *run.waiting_since.get_or_insert(current.at);
    let Some((min, max)) = state
        .sent
        .filter(|_| window.physical_width() == WIDTH && window.physical_height() == HEIGHT)
    else {
        if current.at - waiting_since >= READY_TIMEOUT {
            finish(
                &mut run,
                &mut commands,
                Err(format!(
                    "Timed out waiting for a {WIDTH}×{HEIGHT} subscribed view. The window is {}×{}.",
                    window.physical_width(),
                    window.physical_height()
                )),
            );
        }
        return;
    };
    let first = ChunkCoord::of(min).0;
    let last = ChunkCoord::of(max - IVec3::ONE).0;
    if run.warmup.is_none() {
        let full_view = (min.z..max.z).all(|level| {
            (first.y..=last.y).all(|y| {
                (first.x..=last.x).all(|x| {
                    let coord =
                        ChunkCoord::of(IVec3::new(x * CHUNK_SIZE_XY, y * CHUNK_SIZE_XY, level));
                    slices.tiles(coord, level).is_some()
                })
            })
        });
        if full_view {
            run.warmup = Some(current);
        }
    }
    let Some(start) = run.measurement else {
        let warmed = run.warmup.is_some_and(|warmup| {
            current.at - warmup.at >= WARMUP_TIME && current.frames - warmup.frames >= WARMUP_FRAMES
        });
        if warmed {
            match run.capture.advance(&mut commands) {
                Ok(true) => {
                    run.measurement = Some(current);
                    return;
                }
                Ok(false) => {}
                Err(error) => {
                    finish(&mut run, &mut commands, Err(error));
                    return;
                }
            }
        }
        if current.at - waiting_since >= READY_TIMEOUT {
            finish(
                &mut run,
                &mut commands,
                Err("Timed out warming up and capturing the full default view.".into()),
            );
        }
        return;
    };
    let elapsed = current.at - start.at;
    if elapsed < request.duration {
        return;
    }
    let frame_count = current.frames - start.frames;
    if frame_count == 0 {
        finish(
            &mut run,
            &mut commands,
            Err("No frames were presented during measurement.".into()),
        );
        return;
    }
    let result = write_result(
        request.output.as_deref(),
        elapsed,
        frame_count,
        window.physical_size(),
        &state,
        (min, max),
        (last - first + IVec3::ONE).xy(),
    );
    finish(&mut run, &mut commands, result);
}

fn finish(run: &mut Run, commands: &mut Commands, result: Result<(), String>) {
    run.done = true;
    if let Err(error) = result {
        eprintln!("noumena-client benchmark: {error}");
        commands.write_message(AppExit::error());
    } else {
        commands.write_message(AppExit::Success);
    }
}
