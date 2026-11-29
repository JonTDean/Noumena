//! The scenarios the harness runs and the results it records.

use std::sync::atomic::AtomicBool;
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
pub const SCENARIOS: &[Scenario] = &[Scenario {
    name: "empty-world",
    ticks: 10_000,
}];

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
}

/// Runs `scenario` and measures how fast it ticks. Startup is excluded from the timing.
#[must_use]
pub fn run(scenario: &Scenario, seed: u64) -> PerfResult {
    let config = ServerConfig {
        seed,
        pacing: TickPacing::Unlimited,
        max_ticks: Some(scenario.ticks),
        ..ServerConfig::default()
    };
    let mut app = build_server_app(&config);
    let never = AtomicBool::new(false);
    let started = Instant::now();
    run_until_exit(&mut app, Duration::ZERO, &never);
    let elapsed = started.elapsed().as_secs_f64();
    PerfResult {
        scenario: scenario.name.to_owned(),
        ticks: scenario.ticks,
        elapsed_ms: elapsed * 1000.0,
        ticks_per_second: scenario.ticks as f64 / elapsed.max(f64::EPSILON),
        fps: None,
        memory_bytes: None,
    }
}
