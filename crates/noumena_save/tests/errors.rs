use std::fs;
use std::path::{Path, PathBuf};

use noumena_save::{SAVE_FORMAT_VERSION, SaveData, SaveError, SaveHeader, SaveReader, write_save};

fn sample() -> SaveData {
    let header = SaveHeader {
        format_version: SAVE_FORMAT_VERSION,
        game_version: "0.1.0".to_owned(),
        seed: 7,
        config: [256, 256, 32, 20, 20],
        materials: vec!["noumena.base:air".to_owned()],
        continent: vec![9; 40],
        tick: 10,
        speed: 1,
        view: [0, 0, 0],
        awake: Vec::new(),
    };
    SaveData {
        header,
        chunks: vec![([0, 0, 0], vec![1, 2, 3, 4, 5]), ([1, 0, 0], vec![6, 7])],
    }
}

fn saved(dir: &Path) -> (PathBuf, Vec<u8>) {
    let path = dir.join("world.noumena");
    write_save(&path, &sample()).unwrap();
    let bytes = fs::read(&path).unwrap();
    (path, bytes)
}

/// Opens a save and reads every chunk, returning the first error.
fn load_all(path: &Path) -> Result<(), SaveError> {
    let mut reader = SaveReader::open(path)?;
    for coord in reader.coords() {
        reader.chunk(coord)?;
    }
    Ok(())
}

#[test]
fn newer_version_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut bytes) = saved(dir.path());
    let newer = SAVE_FORMAT_VERSION + 1;
    bytes[8..12].copy_from_slice(&newer.to_le_bytes());
    fs::write(&path, &bytes).unwrap();
    let error = SaveReader::open(&path).expect_err("a newer save is refused");
    assert!(
        matches!(
            error,
            SaveError::UnsupportedVersion {
                found,
                supported: SAVE_FORMAT_VERSION
            } if found == newer
        ),
        "{error:?}"
    );
    assert!(
        error.to_string().contains("newer"),
        "the message says why: {error}"
    );
}

#[test]
fn bad_magic_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut bytes) = saved(dir.path());
    bytes[0] = b'X';
    fs::write(&path, &bytes).unwrap();
    assert!(matches!(SaveReader::open(&path), Err(SaveError::BadMagic)));
    fs::write(&path, b"not a save at all").unwrap();
    assert!(matches!(SaveReader::open(&path), Err(SaveError::BadMagic)));
}

#[test]
fn truncated_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let (path, bytes) = saved(dir.path());
    for len in 0..bytes.len() {
        fs::write(&path, &bytes[..len]).unwrap();
        assert!(
            load_all(&path).is_err(),
            "a save cut to {len} of {} bytes loads",
            bytes.len()
        );
    }
    fs::write(&path, &bytes).unwrap();
    assert!(load_all(&path).is_ok());
}

#[test]
fn any_flipped_byte_is_detected() {
    let dir = tempfile::tempdir().unwrap();
    let (path, bytes) = saved(dir.path());
    for at in 0..bytes.len() {
        let mut damaged = bytes.clone();
        damaged[at] ^= 0x41;
        fs::write(&path, &damaged).unwrap();
        assert!(
            load_all(&path).is_err(),
            "a flipped byte at {at} went unnoticed"
        );
    }
}
