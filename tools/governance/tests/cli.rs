use assert_cmd::Command;

#[test]
fn cli_result_is_independent_of_cwd() {
    let elsewhere = tempfile::TempDir::new().unwrap();
    let output = Command::cargo_bin("noumena-governance")
        .unwrap()
        .current_dir(elsewhere.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "stdout: {stdout}\nstderr: {stderr}"
    );
    assert!(stdout.contains("governance: ok"), "stdout: {stdout}");
}
