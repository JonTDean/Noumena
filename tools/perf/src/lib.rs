//! Noumena's scale-scenario harness: runs headless scenarios, checks results against the
//! per-version budgets in `docs/perf/budgets.toml`, and flags regressions against a
//! previous run.

pub mod budget;
pub mod scenario;
pub mod spike;
