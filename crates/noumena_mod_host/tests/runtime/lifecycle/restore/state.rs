use super::*;

#[test]
fn resume_restores_disabled_system_and_package_bytes_without_initializing_again() {
    let set = packages();
    let (mut source, mut slot) = runtime(
        Scripted {
            fail_run: Some("t.a:zeta"),
            ..Default::default()
        },
        Scripted::default(),
    );
    step(&mut source, &mut slot, 1);
    let packages = set.snapshot_packages(source.state());
    let systems = source.state().snapshot_systems();
    let (mut resumed, mut slot) = runtime(Scripted::default(), Scripted::default());
    let commits = slot.as_ref().unwrap().commits;
    resumed
        .restore_candidate(&mut slot, &set, &packages, &systems, 1, None)
        .unwrap();
    assert_eq!(source.state(), resumed.state());
    assert_eq!(slot.as_ref().unwrap().commits, commits);
    let mut bad = systems;
    bad[0].1 = Some((u32::MAX, 0));
    assert!(
        resumed
            .restore_candidate(&mut slot, &set, &packages, &bad, 1, None)
            .is_err()
    );
}
