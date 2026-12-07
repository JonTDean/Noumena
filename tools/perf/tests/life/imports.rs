use noumena_perf::{budget::Budgets, scenario::PerfResult};
use std::process::Command;

const RECORDED: &str = include_str!("../../../../docs/perf/results-v0.2.json");
const BUDGETS: &str = include_str!("../../../../docs/perf/budgets.toml");

fn imported(name: &str) -> PerfResult {
    let rows: Vec<PerfResult> = serde_json::from_str(RECORDED).unwrap();
    rows.into_iter().find(|r| r.scenario == name).unwrap()
}

fn evidence_ok(row: &PerfResult) -> bool {
    !Budgets::from_toml(BUDGETS)
        .unwrap()
        .check("0.2", std::slice::from_ref(row))
        .unwrap()
        .into_iter()
        .any(|f| {
            matches!(
                f,
                noumena_perf::budget::BudgetFailure::Metric {
                    metric: "evidence",
                    ..
                }
            )
        })
}

fn check_import(edit: impl FnOnce(&mut [PerfResult])) -> std::process::Output {
    let mut rows: Vec<PerfResult> = serde_json::from_str(RECORDED).unwrap();
    edit(&mut rows);
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input.json");
    let config = dir.path().join("budgets.toml");
    std::fs::write(&input, serde_json::to_vec(&rows).unwrap()).unwrap();
    std::fs::write(&config, BUDGETS).unwrap();
    Command::new(env!("CARGO_BIN_EXE_noumena-perf"))
        .args(["run", "--scenario", "empty-world", "--include"])
        .arg(input)
        .arg("--out")
        .arg(dir.path().join("checked.json"))
        .arg("--check")
        .arg(config)
        .args(["--version", "0.2"])
        .output()
        .unwrap()
}

#[test]
fn cli_rejects_an_import_claiming_242_tps_for_ten_ticks_per_second() {
    let out = check_import(|rows| {
        let combined = rows
            .iter_mut()
            .find(|r| r.scenario == "ecology-combined")
            .unwrap();
        combined.elapsed_ms = 102400.;
    });
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("ecology-combined: evidence"));
}

#[test]
fn cli_reports_incomplete_scale_and_path_imports_independently() {
    let out = check_import(|rows| {
        for r in rows {
            if r.scenario == "ecology-combined" {
                r.details.remove("focus_z");
            }
            if r.scenario == "path-cross-level" {
                r.details.remove("query_p50_ns");
            }
        }
    });
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    for name in ["ecology-combined", "path-cross-level"] {
        assert!(stdout.contains(&format!("{name}: evidence")), "{stdout}");
    }
}

#[test]
fn imports_require_each_reported_population_and_path_observation() {
    for name in [
        "animals-10k",
        "plants-50k",
        "ecology-combined",
        "ecology-soak",
        "path-cross-level",
    ] {
        let r = imported(name);
        assert!(evidence_ok(&r), "{name}");
        for key in r.details.keys() {
            let mut bad = r.clone();
            bad.details.remove(key);
            assert!(!evidence_ok(&bad), "{name}: accepted missing {key}");
        }
    }
}

#[test]
fn inconsistent_distributions_and_population_bounds_fail() {
    for (name, key, value) in [
        ("path-cross-level", "query_p50_ns", u64::MAX),
        ("path-cross-level", "query_p95_ns", 0),
        ("path-cross-level", "max_edges", 1),
        ("path-cross-level", "domain_builds", 0),
        ("path-cross-level", "domain_p99_ns", 0),
        ("ecology-combined", "focus_x", u64::MAX),
        ("ecology-combined", "focus_z", u64::MAX),
        ("ecology-combined", "measured_start_plants", 1),
        ("ecology-soak", "messages_drained", 7),
        ("ecology-soak", "animals_per_chunk", 1),
    ] {
        let mut bad = imported(name);
        bad.details.insert(key.into(), value);
        assert!(!evidence_ok(&bad), "{name}: accepted {key}={value}");
    }
    let mut r = imported("plants-50k");
    r.ticks_per_second = r.ticks_per_second.next_up();
    assert!(evidence_ok(&r), "one unit of rounding should pass");
}

#[test]
fn reported_zero_inputs_are_distinct_from_omitted_inputs() {
    let mut r = imported("plants-50k");
    // A recording can start at founding, on a valid habitat origin and ground level zero.
    for key in [
        "seed",
        "warmup_ticks",
        "habitat_min_x",
        "habitat_min_y",
        "focus_x",
        "focus_y",
        "focus_z",
    ] {
        r.details.insert(key.into(), 0);
    }
    r.details
        .insert("measured_start_plants".into(), r.details["initial_plants"]);
    assert!(evidence_ok(&r));
    let mut path = imported("path-cross-level");
    path.details.insert("seed".into(), 0);
    path.details.insert("query_p50_ns".into(), 0);
    assert!(evidence_ok(&path));
}
