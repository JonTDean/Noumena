//! Scripted native acceptance using game input, owned messages and presented-window captures.
mod controls;
#[path = "../probe/mod.rs"]
mod probe;
mod script;
use bevy::{
    input::ButtonState::{Pressed, Released},
    prelude::*,
    winit::WinitSettings,
};
use controls::{full, key};
use noumena_client::{
    LatestServerStatus, LocalServerHandle, ServerMessages, WindowedOptions, build_windowed_app,
    render::{LifeBatch, RenderView},
};
use noumena_server::{ClientMessage, LifeState, ServerConfig, ServerMessage};
use noumena_sim::SimSpeed;
use std::{collections::HashMap, path::PathBuf, process::ExitCode};

#[derive(Default, Debug)]
enum Stage {
    #[default]
    Menu,
    Scene,
    FirstShot,
    Pan,
    Shifted,
    SecondShot,
    Save,
    Away,
    Load,
    Restored,
    Continue,
    ThirdShot,
    Done,
}
#[derive(Resource)]
struct Run {
    dir: PathBuf,
    stage: Stage,
    first: RenderView,
    saved: RenderView,
    frame: u32,
    positions: HashMap<u64, IVec3>,
    moved: Option<(u64, IVec3, IVec3)>,
}
fn command(world: &World, m: ClientMessage) {
    world.resource::<LocalServerHandle>().send(m).unwrap();
}
fn main() -> ExitCode {
    let Some(dir) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: ecology_probe NEW_OUTPUT_DIRECTORY");
        return ExitCode::FAILURE;
    };
    std::fs::create_dir(&dir).expect("new capture directory");
    let config = ServerConfig {
        seed: 0,
        speed: SimSpeed::Paused,
        ..default()
    };
    let mut app = build_windowed_app(config, WindowedOptions::default());
    probe::install(&mut app);
    app.insert_resource(WinitSettings::continuous())
        .init_resource::<probe::Saved>()
        .insert_resource(Run {
            dir,
            stage: Stage::Menu,
            first: default(),
            saved: default(),
            frame: 0,
            positions: default(),
            moved: None,
        })
        .add_systems(PostUpdate, script::step);
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
