use super::*;

#[test]
fn selected_package_roots_survive_fresh_save_and_configured_load() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("package.toml"),
        "id='test.cli'\nversion='1.0.0'\napi={major=0,minor=1}\n",
    )
    .unwrap();
    let path = root.join("saved");
    let save = path.to_str().unwrap();
    let package = root.to_str().unwrap();
    let fresh = stdout_of(&[
        "--seed",
        "1",
        "--ticks",
        "0",
        "--mod",
        package,
        "--save-on-exit",
        save,
    ]);
    assert_eq!(
        stdout_of(&["--load", save, "--ticks", "0", "--mod", package]),
        fresh
    );
    server()
        .args(["--load", save, "--ticks", "0"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("test.cli"));
}

#[test]
fn dedicated_console_reports_the_tick_boundary_reload_outcome() {
    let mut command = server();
    let result = command
        .args(["--dev-console", "--ticks", "3", "--tps", "20"])
        .write_stdin("reload\n")
        .assert();
    if cfg!(debug_assertions) {
        result
            .success()
            .stderr(predicate::str::contains("reloaded packages at tick"));
    } else {
        result
            .failure()
            .stderr(predicate::str::contains("development build"));
    }
}
