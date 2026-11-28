//! The scenarios the harness runs and the results it records.

use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use noumena_server::{ServerConfig, build_server_app, run_until_exit};
use noumena_sim::TickPacing;
use serde::{Deserialize, Serialize};

/// One headless run: a server with `probes` probes, ticked `ticks` times as fast as possible.
#[derive(Clone, Copy, Debug)]
pub struct Scenario {
    pub name: &'static str,
    pub probes: u32,
    pub ticks: u64,
}

/// Every scenario the harness runs. v0.0 has a single trivial one; later versions add the
/// scale scenarios their budgets name.
pub const SCENARIOS: &[Scenario] = &[Scenario {
    name: "probe-16",
    probes: 16,
    ticks: 10_000,
}];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PerfResult {
    pub scenario: String,
    pub ticks: u64,
    pub elapsed_ms: f64,
    pub ticks_per_second: f64,
}

/// Runs `scenario` and measures how fast it ticks. Startup is excluded from the timing.
#[must_use]
pub fn run(scenario: &Scenario, seed: u64) -> PerfResult {
    let config = ServerConfig {
        seed,
        pacing: TickPacing::Unlimited,
        max_ticks: Some(scenario.ticks),
        probes: scenario.probes,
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
    }
}
