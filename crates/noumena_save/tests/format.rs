use std::fs;

use noumena_save::{SAVE_FORMAT_VERSION, SaveData, SaveHeader, SaveReader, write_save};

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
fn round_trip_preserves_header_and_chunks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    let data = sample();
    write_save(&path, &data).unwrap();
    let mut reader = SaveReader::open(&path).unwrap();
    assert_eq!(reader.header(), &data.header);
    let coords: Vec<[i32; 3]> = data.chunks.iter().map(|(c, _)| *c).collect();
    assert_eq!(reader.coords(), coords);
    for (coord, bytes) in &data.chunks {
        assert_eq!(reader.chunk(*coord).unwrap().as_ref(), Some(bytes));
    }
    assert_eq!(reader.chunk([9, 9, 9]).unwrap(), None);
    let mut second = sample();
    second.header.tick = 1200;
    second.chunks.pop();
    write_save(&path, &second).unwrap();
    let reader = SaveReader::open(&path).unwrap();
    assert_eq!(
        (reader.header().tick, reader.coords().len()),
        (1200, 2),
        "a rewrite replaces the file"
    );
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

#[path = "ecology/migration.rs"]
mod migration;

#[test]
fn format_three_reads_wide_species_and_mod_state_before_any_terrain() {
    use noumena_save::{ecology::v3, mods, write_session};
    let mut terrain = sample();
    terrain.header.format_version = 3;
    let mut ecology = v3::EcologyData::default();
    ecology.plants.push(v3::Plant {
        id: 81,
        species: 301,
        position: [0, 1, 2],
        biomass: 4,
        age_ticks: 5,
        growth_remainder: 2,
        last_accounted: 599,
        next_update: 602,
    });
    let envelope = mods::Envelope {
        last_id: 999,
        ..Default::default()
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v3.nsave");
    let hashes: Vec<_> = terrain.chunks.iter().map(|(c, _)| (*c, 1)).collect();
    write_session(&path, &terrain, &[], Some(&hashes), &ecology, &envelope).unwrap();
    let mut reader = SaveReader::open(&path).unwrap();
    assert_eq!(reader.take_session().unwrap(), (ecology, envelope));
    assert_eq!(reader.payload_reads(), 0);
    for (coord, payload) in terrain.chunks {
        assert_eq!(reader.chunk(coord).unwrap(), Some(payload));
    }
    let bytes = fs::read(&path).unwrap();
    let mut at = 12;
    for _ in 0..3 {
        at += 12 + u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    }
    for bad in [0, 4, 12] {
        let mut damaged = bytes.clone();
        damaged[at + bad] ^= 0xff;
        fs::write(&path, damaged).unwrap();
        assert!(SaveReader::open(&path).is_err());
    }
    let mut oversized = bytes;
    oversized[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    fs::write(&path, oversized).unwrap();
    assert!(
        matches!(SaveReader::open(&path), Err(noumena_save::SaveError::Corrupt(error)) if error.contains("limit"))
    );
}

#[path = "ecology/limits.rs"]
mod limits;
