//! Exercise the command-line boundary for measured client data and scenario selection.
use std::process::Command;

#[test]
fn imported_frame_measurement_is_checked_and_preserved() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("client.json");
    let output = dir.path().join("results.json");
    let budgets = dir.path().join("budgets.toml");
    std::fs::write(&input, r#"[{"scenario":"client-wide-view","ticks":0,"elapsed_ms":30000.0,"ticks_per_second":0.0,"fps":61.0}]"#).unwrap();
    std::fs::write(
        &budgets,
        "[[budget]]\nversion='0.1'\nscenario='client-wide-view'\nmin_fps=60.0\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_noumena-perf"))
        .args(["run", "--scenario", "empty-world", "--out"])
        .arg(&output)
        .arg("--include")
        .arg(&input)
        .arg("--check")
        .arg(&budgets)
        .args(["--version", "0.1"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let results: Vec<noumena_perf::scenario::PerfResult> =
        serde_json::from_slice(&std::fs::read(output).unwrap()).unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[1].fps, Some(61.0));
}

#[test]
fn unknown_selection_fails_without_writing_results() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("results.json");
    let run = Command::new(env!("CARGO_BIN_EXE_noumena-perf"))
        .args(["run", "--scenario", "typo", "--out"])
        .arg(&output)
        .output()
        .unwrap();
    assert!(!run.status.success());
    assert!(String::from_utf8_lossy(&run.stderr).contains("unknown scenario"));
    assert!(!output.exists());
}
