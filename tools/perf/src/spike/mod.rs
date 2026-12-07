//! One independent run of the public mod spike. The driver interleaves fresh paired worlds.
mod observe;
mod world;
use super::scenario::ScenarioError;
use noumena_core::SimTick;
use noumena_mod_sdk::ComponentId;
use noumena_sim::{ModDiagnostics, ModStorage, ecology::EcologyState};
use serde_json::{Value, json};
use std::{path::Path, time::Instant};

const WARMUP: u64 = 4;
const TICKS: u64 = 12;

pub fn run(root: &Path, backend: &str, mods: bool, observe: bool) -> Result<Value, ScenarioError> {
    let start = Instant::now();
    let (mut app, pawn) = world::build(root, backend, mods)?;
    let setup_ns = start.elapsed().as_nanos() as u64;
    let counts = |app: &bevy_app::App, pawn: ComponentId| {
        let w = app.world();
        let life = w.resource::<EcologyState>();
        [
            w.resource::<ModStorage>().components.records(pawn).count(),
            life.animals().len(),
            life.plants().len(),
        ]
    };
    let founders = counts(&app, pawn);
    if founders != [1000, 10000, 20000] {
        return Err(format!("founder shortfall: {founders:?}").into());
    }
    let initial = world::ecology_hash(&app)?;
    if observe {
        observe::take();
        app.insert_resource(observe::probe());
    }
    let mut timings = Vec::new();
    let mut traces = Vec::new();
    let mut cold = None;
    let mut effects = [[0; 4]; 3];
    for tick in 1..=WARMUP + TICKS {
        let start = Instant::now();
        app.update();
        let ns = start.elapsed().as_nanos() as u64;
        if app.world().resource::<SimTick>().get() != tick {
            return Err(format!("server failed to advance to {tick}").into());
        }
        if let Some(error) = app.world().resource::<ModDiagnostics>().0.front() {
            return Err(error.to_string().into());
        }
        if mods {
            effects = world::receipts(&app, pawn, tick)?;
        }
        if tick > WARMUP {
            timings.push(ns);
        }
        if observe {
            let work = observe::take();
            if tick == 1 {
                cold = Some(work);
            } else if tick > WARMUP {
                traces.push(work);
            }
        }
    }
    Ok(json!({
        "backend":backend,"mods":mods,"observed":observe,"setup_ns":setup_ns,
        "warmup":WARMUP,"founders":founders,"final_counts":counts(&app,pawn),
        "initial_ecology":initial,"final_ecology":world::ecology_hash(&app)?,
        "tick_ns":timings,"trace":traces,"cold":cold,"guest_effects":effects
    }))
}
