use noumena_perf::budget::{BudgetFailure, Budgets, PerfError, regressions};
use noumena_perf::scenario::PerfResult;

const BUDGETS: &str = r#"
[[budget]]
version = "0.0"
scenario = "probe-16"
min_ticks_per_second = 5000.0
"#;

fn result(scenario: &str, tps: f64) -> PerfResult {
    PerfResult {
        scenario: scenario.into(),
        ticks: 1000,
        elapsed_ms: 1.0,
        ticks_per_second: tps,
        fps: None,
        memory_bytes: None,
        details: Default::default(),
    }
}

#[test]
fn parses_budget_file() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("budgets.toml");
    std::fs::write(&path, BUDGETS).unwrap();
    let budgets = Budgets::load(&path).unwrap();
    assert_eq!(
        budgets.check("0.0", &[result("probe-16", 6000.0)]).unwrap(),
        vec![]
    );
}

#[test]
fn result_below_budget_fails() {
    let budgets = Budgets::from_toml(BUDGETS).unwrap();
    let failures = budgets.check("0.0", &[result("probe-16", 4999.0)]).unwrap();
    assert_eq!(
        failures,
        vec![BudgetFailure::BelowMinimum {
            scenario: "probe-16".into(),
            measured: 4999.0,
            minimum: 5000.0
        }]
    );
}

#[test]
fn result_equal_to_budget_passes() {
    let budgets = Budgets::from_toml(BUDGETS).unwrap();
    assert_eq!(
        budgets.check("0.0", &[result("probe-16", 5000.0)]).unwrap(),
        vec![]
    );
}

#[test]
fn missing_result_for_budgeted_scenario_fails() {
    let budgets = Budgets::from_toml(BUDGETS).unwrap();
    let failures = budgets.check("0.0", &[result("other", 9999.0)]).unwrap();
    assert_eq!(
        failures,
        vec![BudgetFailure::MissingResult {
            scenario: "probe-16".into()
        }]
    );
}

#[test]
fn version_without_budgets_is_an_error() {
    let budgets = Budgets::from_toml(BUDGETS).unwrap();
    match budgets.check("9.9", &[]) {
        Err(PerfError::NoBudgets(v)) => assert_eq!(v, "9.9"),
        other => panic!("expected NoBudgets, got {other:?}"),
    }
}

#[test]
fn regression_beyond_tolerance_flagged() {
    let baseline = [result("probe-16", 1000.0)];
    assert_eq!(
        regressions(&baseline, &[result("probe-16", 899.0)], 0.10).len(),
        1
    );
    assert_eq!(
        regressions(&baseline, &[result("probe-16", 900.0)], 0.10),
        vec![]
    );
}

#[test]
fn measured_life_gates_are_required() {
    use noumena_perf::scenario::SCENARIOS;
    let budgets = Budgets::from_toml(include_str!("../../../docs/perf/budgets.toml")).unwrap();
    let failures = budgets.check("0.2", &[]).unwrap();
    for name in [
        "animals-10k",
        "plants-50k",
        "ecology-combined",
        "path-cross-level",
        "ecology-soak",
    ] {
        assert!(SCENARIOS.iter().any(|s| s.name == name), "{name}");
        assert!(
            failures.iter().any(|f| f.to_string().contains(name)),
            "{name}"
        );
    }
}
