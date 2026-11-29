//! Evaluation of every configured bound; absent and non-finite observations fail.

use super::{BudgetFailure, Budgets, PerfError};
use crate::scenario::PerfResult;

fn failure(scenario: &str, metric: &'static str, reason: impl Into<String>) -> BudgetFailure {
    BudgetFailure::Metric {
        scenario: scenario.into(),
        metric,
        reason: reason.into(),
    }
}

fn compare(
    scenario: &str,
    metric: &'static str,
    measured: Option<f64>,
    bound: f64,
    minimum: bool,
) -> Option<BudgetFailure> {
    let Some(value) = measured else {
        return Some(failure(scenario, metric, "not measured"));
    };
    if !value.is_finite() || value < 0.0 {
        return Some(failure(
            scenario,
            metric,
            "measurement must be finite and nonnegative",
        ));
    }
    let passes = if minimum {
        value >= bound
    } else {
        value <= bound
    };
    if passes {
        return None;
    }
    if metric == "ticks_per_second" {
        return Some(BudgetFailure::BelowMinimum {
            scenario: scenario.into(),
            measured: value,
            minimum: bound,
        });
    }
    let relation = if minimum {
        "below minimum"
    } else {
        "above maximum"
    };
    Some(failure(
        scenario,
        metric,
        format!("{value} is {relation} {bound}"),
    ))
}

impl Budgets {
    pub fn check(
        &self,
        version: &str,
        results: &[PerfResult],
    ) -> Result<Vec<BudgetFailure>, PerfError> {
        let budgets: Vec<_> = self
            .budget
            .iter()
            .filter(|b| b.version == version)
            .collect();
        if budgets.is_empty() {
            return Err(PerfError::NoBudgets(version.into()));
        }
        let mut failures = Vec::new();
        for b in budgets {
            let mut matches = results.iter().filter(|r| r.scenario == b.scenario);
            let Some(r) = matches.next() else {
                failures.push(BudgetFailure::MissingResult {
                    scenario: b.scenario.clone(),
                });
                continue;
            };
            if matches.next().is_some() {
                failures.push(failure(
                    &b.scenario,
                    "result",
                    "duplicate scenario measurements",
                ));
                continue;
            }
            if version == "0.2"
                && let Err(e) = super::life::validate(r)
            {
                failures.push(failure(&b.scenario, "evidence", e));
            }
            for (name, value, bound, minimum) in [
                (
                    "ticks_per_second",
                    Some(r.ticks_per_second),
                    b.min_ticks_per_second,
                    true,
                ),
                ("elapsed_ms", Some(r.elapsed_ms), b.max_ms, false),
                ("fps", r.fps, b.min_fps, true),
            ] {
                if let Some(bound) = bound {
                    failures.extend(compare(&b.scenario, name, value, bound, minimum));
                }
            }
            if let Some(minimum) = b.min_ticks
                && r.ticks < minimum
            {
                failures.push(failure(
                    &b.scenario,
                    "ticks",
                    format!("{} below {minimum}", r.ticks),
                ));
            }
            if let Some(limit) = b.max_memory_bytes {
                match r.memory_bytes {
                    None => failures.push(failure(&b.scenario, "memory_bytes", "not measured")),
                    Some(value) if value > limit => failures.push(failure(
                        &b.scenario,
                        "memory_bytes",
                        format!("{value} exceeds {limit}"),
                    )),
                    Some(_) => {}
                }
            }
        }
        Ok(failures)
    }
}
