use noumena_perf::budget::Budgets;
use noumena_perf::scenario::PerfResult;

fn budget(metric: &str) -> Budgets {
    Budgets::from_toml(&format!(
        "[[budget]]\nversion = \"0.1\"\nscenario = \"measured\"\n{metric}\n"
    ))
    .unwrap()
}

fn measured(extra: serde_json::Value) -> PerfResult {
    let mut value = serde_json::json!({
        "scenario": "measured", "ticks": 0, "elapsed_ms": 3001.0,
        "ticks_per_second": 180.0
    });
    value
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    serde_json::from_value(value).unwrap()
}

#[test]
fn max_ms_budget_fails_when_slower() {
    let rules = budget("max_ms = 3000.0");
    assert!(
        !rules
            .check("0.1", &[measured(serde_json::json!({}))])
            .unwrap()
            .is_empty()
    );
    assert!(
        rules
            .check(
                "0.1",
                &[measured(serde_json::json!({"elapsed_ms": 3000.0}))]
            )
            .unwrap()
            .is_empty()
    );
}

#[test]
fn min_fps_requires_a_real_measurement() {
    let rules = budget("min_fps = 60.0");
    for extra in [serde_json::json!({}), serde_json::json!({"fps": 59.0})] {
        assert!(!rules.check("0.1", &[measured(extra)]).unwrap().is_empty());
    }
    assert!(
        rules
            .check("0.1", &[measured(serde_json::json!({"fps": 60.0}))])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn memory_limit_and_multiple_metrics_are_all_enforced() {
    let rules = budget("min_ticks_per_second = 180.0\nmax_memory_bytes = 536870912");
    assert!(
        rules
            .check(
                "0.1",
                &[measured(serde_json::json!({"memory_bytes": 536870912}))]
            )
            .unwrap()
            .is_empty()
    );
    for extra in [
        serde_json::json!({}),
        serde_json::json!({"memory_bytes": 536870913}),
        serde_json::json!({"memory_bytes": 100, "ticks_per_second": 179.0}),
    ] {
        assert!(!rules.check("0.1", &[measured(extra)]).unwrap().is_empty());
    }
}

#[test]
fn invalid_or_empty_budget_is_rejected() {
    for metric in [
        "",
        "max_ms = -1.0",
        "min_fps = 0.0",
        "max_ms = nan",
        "min_ticks_per_second = inf",
        "max_memory_bytes = 0",
    ] {
        let input = format!("[[budget]]\nversion=\"0.1\"\nscenario=\"measured\"\n{metric}");
        assert!(Budgets::from_toml(&input).is_err(), "accepted {metric:?}");
    }
}

#[test]
fn non_finite_or_negative_observations_never_pass() {
    let rules = budget("min_ticks_per_second = 180.0");
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        let mut result = measured(serde_json::json!({}));
        result.ticks_per_second = value;
        assert!(!rules.check("0.1", &[result]).unwrap().is_empty());
    }
}

#[test]
fn missing_and_duplicate_scenario_results_fail() {
    let rules = budget("max_ms = 3000.0");
    assert!(!rules.check("0.1", &[]).unwrap().is_empty());
    let result = measured(serde_json::json!({"elapsed_ms": 10.0}));
    assert!(
        !rules
            .check("0.1", &[result.clone(), result])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn direct_deserialization_cannot_bypass_budget_validation() {
    for metric in ["", "min_fps = -1.0", "max_ms = nan"] {
        let input = format!("[[budget]]\nversion=\"0.1\"\nscenario=\"measured\"\n{metric}");
        assert!(
            toml::from_str::<Budgets>(&input).is_err(),
            "accepted {metric:?}"
        );
    }
}
