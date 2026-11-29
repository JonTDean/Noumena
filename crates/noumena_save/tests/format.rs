use std::fs;

use noumena_save::{SAVE_FORMAT_VERSION, SaveData, SaveHeader, write_save};

fn sample() -> SaveData {
    let header = SaveHeader {
        format_version: SAVE_FORMAT_VERSION,
        game_version: "0.1.0".to_owned(),
        seed: 42,
        config: [256, 256, 32, 20, 20],
        materials: vec![
            "noumena.base:air".to_owned(),
            "noumena.base:granite".to_owned(),
        ],
        continent: vec![1, 2, 3, 4],
        tick: 600,
        speed: 2,
        view: [100, -5, 30],
        awake: vec![[3, 1, 0]],
    };
    let chunks = vec![
        ([0, 0, 1], vec![10, 11, 12]),
        ([1, 0, 1], vec![20]),
        ([0, 1, 2], vec![30, 31]),
    ];
    SaveData { header, chunks }
}

/// Sixteen bytes per line, in hex.
fn hex(bytes: &[u8]) -> String {
    let lines = bytes.chunks(16).map(|line| {
        line.iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .join(" ")
    });
    lines.collect::<Vec<_>>().join("\n")
}

#[test]
fn header_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    write_save(&path, &sample()).unwrap();
    insta::assert_snapshot!(hex(&fs::read(&path).unwrap()));
}

#[test]
fn atomic_write_leaves_no_tmp_on_success() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    write_save(&path, &sample()).unwrap();
    let names: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names, vec!["world.noumena".to_owned()]);
}

#[cfg(unix)]
#[test]
fn failed_write_keeps_original() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    write_save(&path, &sample()).unwrap();
    let original = fs::read(&path).unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let probe = dir.path().join("probe");
    if fs::write(&probe, b"").is_ok() {
        // Running as root: permissions don't stop writes, so this can't be tested here.
        fs::remove_file(&probe).unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
        eprintln!("skipped: the directory stays writable for this user");
        return;
    }
    let mut changed = sample();
    changed.header.tick = 9999;
    let result = write_save(&path, &changed);
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(result.is_err(), "writing into a read-only directory fails");
    assert_eq!(
        fs::read(&path).unwrap(),
        original,
        "the original save is untouched"
    );
}
