//! Performance budgets per version, and regression detection against a baseline.

use std::fmt;
use std::path::Path;

use serde::Deserialize;

use crate::scenario::PerfResult;

#[derive(Deserialize, Clone, Debug, PartialEq)]
struct Budget {
    version: String,
    scenario: String,
    min_ticks_per_second: f64,
}

/// The budgets file: `[[budget]]` tables with `version`, `scenario` and
/// `min_ticks_per_second`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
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
}

impl fmt::Display for BudgetFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BelowMinimum {
                scenario,
                measured,
                minimum,
            } => {
                write!(
                    f,
                    "{scenario}: {measured:.0} ticks/s is below the budget of {minimum:.0}"
                )
            }
            Self::MissingResult { scenario } => write!(f, "{scenario}: budgeted but not run"),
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

impl Budgets {
    pub fn from_toml(text: &str) -> Result<Budgets, PerfError> {
        toml::from_str(text).map_err(|e| PerfError::Parse(e.to_string()))
    }

    pub fn load(path: &Path) -> Result<Budgets, PerfError> {
        Self::from_toml(&std::fs::read_to_string(path).map_err(PerfError::Io)?)
    }

    /// Checks `results` against every budget for `version`. A version with no budgets is
    /// an error, because every milestone must set them.
    pub fn check(
        &self,
        version: &str,
        results: &[PerfResult],
    ) -> Result<Vec<BudgetFailure>, PerfError> {
        let budgets: Vec<&Budget> = self
            .budget
            .iter()
            .filter(|b| b.version == version)
            .collect();
        if budgets.is_empty() {
            return Err(PerfError::NoBudgets(version.to_owned()));
        }
        let failures = budgets.into_iter().filter_map(|b| {
            let scenario = b.scenario.clone();
            match results.iter().find(|r| r.scenario == b.scenario) {
                None => Some(BudgetFailure::MissingResult { scenario }),
                Some(r) if r.ticks_per_second < b.min_ticks_per_second => {
                    let (measured, minimum) = (r.ticks_per_second, b.min_ticks_per_second);
                    Some(BudgetFailure::BelowMinimum {
                        scenario,
                        measured,
                        minimum,
                    })
                }
                Some(_) => None,
            }
        });
        Ok(failures.collect())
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
