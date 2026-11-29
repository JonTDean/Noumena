//! Performance budgets per version, with explicit metrics and fail-closed validation.

mod check;
mod life;

use crate::scenario::PerfResult;
use serde::Deserialize;
use std::fmt;
use std::path::Path;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct Budget {
    version: String,
    scenario: String,
    min_ticks_per_second: Option<f64>,
    max_ms: Option<f64>,
    min_fps: Option<f64>,
    max_memory_bytes: Option<u64>,
    min_ticks: Option<u64>,
}

/// Per-version scenario bounds. Each entry needs at least one positive finite metric.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(try_from = "RawBudgets")]
pub struct Budgets {
    budget: Vec<Budget>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BudgetFailure {
    BelowMinimum {
        scenario: String,
        measured: f64,
        minimum: f64,
    },
    MissingResult {
        scenario: String,
    },
    Metric {
        scenario: String,
        metric: &'static str,
        reason: String,
    },
}

impl fmt::Display for BudgetFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BelowMinimum {
                scenario,
                measured,
                minimum,
            } => write!(
                f,
                "{scenario}: {measured:.0} ticks/s is below the budget of {minimum:.0}"
            ),
            Self::MissingResult { scenario } => write!(f, "{scenario}: budgeted but not run"),
            Self::Metric {
                scenario,
                metric,
                reason,
            } => write!(f, "{scenario}: {metric}: {reason}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Regression {
    pub scenario: String,
    pub baseline: f64,
    pub current: f64,
}

impl fmt::Display for Regression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (scenario, baseline, current) = (&self.scenario, self.baseline, self.current);
        write!(
            f,
            "{scenario}: {current:.0} ticks/s regressed from {baseline:.0}"
        )
    }
}

#[derive(Debug)]
pub enum PerfError {
    Io(std::io::Error),
    Parse(String),
    NoBudgets(String),
}

impl fmt::Display for PerfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "cannot read file: {e}"),
            Self::Parse(e) => write!(f, "cannot parse file: {e}"),
            Self::NoBudgets(v) => write!(f, "no budgets are set for version {v}"),
        }
    }
}
impl std::error::Error for PerfError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBudgets {
    budget: Vec<Budget>,
}

impl TryFrom<RawBudgets> for Budgets {
    type Error = String;

    fn try_from(raw: RawBudgets) -> Result<Self, Self::Error> {
        let mut names = std::collections::BTreeSet::new();
        for b in &raw.budget {
            let metrics = [b.min_ticks_per_second, b.max_ms, b.min_fps];
            let floats = metrics.into_iter().flatten().collect::<Vec<_>>();
            let valid = !b.scenario.trim().is_empty()
                && !b.version.trim().is_empty()
                && (!floats.is_empty() || b.max_memory_bytes.is_some() || b.min_ticks.is_some())
                && floats.iter().all(|v| v.is_finite() && *v > 0.0)
                && b.max_memory_bytes != Some(0)
                && b.min_ticks != Some(0)
                && names.insert((&b.version, &b.scenario));
            if !valid {
                return Err(format!(
                    "invalid or duplicate budget for {}:{}",
                    b.version, b.scenario
                ));
            }
        }
        Ok(Self { budget: raw.budget })
    }
}

impl Budgets {
    pub fn from_toml(text: &str) -> Result<Budgets, PerfError> {
        toml::from_str(text).map_err(|e| PerfError::Parse(e.to_string()))
    }

    pub fn load(path: &Path) -> Result<Budgets, PerfError> {
        Self::from_toml(&std::fs::read_to_string(path).map_err(PerfError::Io)?)
    }
}

/// Scenarios whose ticks per second fell more than `tolerance` (a fraction, e.g. `0.10`)
/// below the baseline. Scenarios missing from either side are ignored.
#[must_use]
pub fn regressions(
    baseline: &[PerfResult],
    current: &[PerfResult],
    tolerance: f64,
) -> Vec<Regression> {
    current
        .iter()
        .filter_map(|c| {
            let b = baseline.iter().find(|b| b.scenario == c.scenario)?;
            let floor = b.ticks_per_second * (1.0 - tolerance);
            (c.ticks_per_second < floor - 1e-9).then(|| Regression {
                scenario: c.scenario.clone(),
                baseline: b.ticks_per_second,
                current: c.ticks_per_second,
            })
        })
        .collect()
}
