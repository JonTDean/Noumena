//! The scenarios the harness runs and the results it records.

mod idle;
mod life;
mod liquid;
mod load;
mod multiplayer;
mod pawns;
mod world;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use noumena_server::{ServerConfig, build_server_app, run_until_exit};
use noumena_sim::TickPacing;
use serde::{Deserialize, Serialize};

/// One headless run: a server with the default world, ticked `ticks` times as fast as possible.
#[derive(Clone, Copy, Debug)]
pub struct Scenario {
    pub name: &'static str,
    pub ticks: u64,
}

/// Every scenario the harness runs. Each version adds the scale scenarios its budgets name.
pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "v1-minspec",
        ticks: 256,
    },
    Scenario {
        name: "raid-100",
        ticks: 256,
    },
    Scenario {
        name: "living-settlement-1k",
        ticks: 1024,
    },
    Scenario {
        name: "worlds-background",
        ticks: 512,
    },
    Scenario {
        name: "multiplayer-8",
        ticks: 256,
    },
    Scenario {
        name: "events-200",
        ticks: 512,
    },
    Scenario {
        name: "pawns-1k",
        ticks: 512,
    },
    Scenario {
        name: "ecology-soak",
        ticks: 100_000,
    },
    Scenario {
        name: "animals-10k",
        ticks: 1024,
    },
    Scenario {
        name: "plants-50k",
        ticks: 1024,
    },
    Scenario {
        name: "ecology-combined",
        ticks: 1024,
    },
    Scenario {
        name: "ecology-limits",
        ticks: 1024,
    },
    Scenario {
        name: "path-cross-level",
        ticks: 0,
    },
    Scenario {
        name: "empty-world",
        ticks: 10_000,
    },
    Scenario {
        name: "idle-world",
        ticks: 10_000,
    },
    Scenario {
        name: "new-world-first-view",
        ticks: 0,
    },
    Scenario {
        name: "load-500-chunks",
        ticks: 0,
    },
    Scenario {
        name: "dam-break-6-chunks",
        ticks: 1800,
    },
    Scenario {
        name: "dam-break-memory",
        ticks: 1800,
    },
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PerfResult {
    pub scenario: String,
    pub ticks: u64,
    pub elapsed_ms: f64,
    pub ticks_per_second: f64,
    /// Present only when a graphical run actually measured frame rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    /// Measured world-data memory, not an estimate substituted for a measurement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub details: BTreeMap<String, u64>,
}

pub type ScenarioError = Box<dyn std::error::Error>;

impl PerfResult {
    pub(crate) fn measured(name: &str, ticks: u64, elapsed: Duration) -> Self {
        Self {
            scenario: name.into(),
            ticks,
            elapsed_ms: elapsed.as_secs_f64() * 1000.0,
            ticks_per_second: ticks as f64 / elapsed.as_secs_f64().max(f64::EPSILON),
            fps: None,
            memory_bytes: None,
            details: BTreeMap::new(),
        }
    }
}

/// Runs the named scenario. Startup is included only in first-view/load measurements.
pub fn run(scenario: &Scenario, seed: u64) -> Result<PerfResult, ScenarioError> {
    match scenario.name {
        "v1-minspec" => multiplayer::minspec::run(scenario, seed),
        "raid-100" => multiplayer::factions::run(scenario, seed),
        "living-settlement-1k" => multiplayer::settlement::run(scenario, seed),
        "worlds-background" => multiplayer::worlds::run(scenario, seed),
        "multiplayer-8" => multiplayer::run(scenario, seed),
        "events-200" => pawns::events::run(scenario, seed),
        "pawns-1k" => pawns::run(scenario, seed),
        "path-cross-level" => life::routes(seed),
        "ecology-soak" | "animals-10k" | "plants-50k" | "ecology-combined" | "ecology-limits" => {
            life::run(scenario, seed)
        }
        "empty-world" => Ok(tick_world(scenario, seed)),
        "idle-world" => idle::run(scenario, seed),
        "new-world-first-view" => world::first_view(seed),
        "load-500-chunks" => load::run(seed),
        "dam-break-6-chunks" | "dam-break-memory" => liquid::run(scenario, seed),
        name => Err(format!("unknown performance scenario {name:?}").into()),
    }
}

fn tick_world(scenario: &Scenario, seed: u64) -> PerfResult {
    let config = ServerConfig {
        seed,
        pacing: TickPacing::Unlimited,
        max_ticks: Some(scenario.ticks),
        ..ServerConfig::default()
    };
    let mut app = build_server_app(&config);
    let started = Instant::now();
    run_until_exit(
        &mut app,
        Duration::ZERO,
        &std::sync::atomic::AtomicBool::new(false),
    );
    let mut result = PerfResult::measured(scenario.name, scenario.ticks, started.elapsed());
    result.details.insert(
        "final_tick".into(),
        app.world().resource::<noumena_core::SimTick>().get(),
    );
    result.memory_bytes = Some(
        app.world()
            .resource::<noumena_world::ChunkStore>()
            .memory_bytes() as u64,
    );
    result
}
