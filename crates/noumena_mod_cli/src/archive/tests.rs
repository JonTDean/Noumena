use super::unpack;
use std::{fs, path::Path};

fn entry(tar: &mut tar::Builder<Vec<u8>>, name: &[u8], kind: tar::EntryType, bytes: &[u8]) {
    let mut header = tar::Header::new_gnu();
    header.as_old_mut().name[..name.len()].copy_from_slice(name);
    header.set_entry_type(kind);
    header.set_mode(0o644);
    header.set_size(bytes.len() as u64);
    header.set_cksum();
    tar.append(&header, bytes).unwrap();
}

fn refuses(root: &Path, tar: tar::Builder<Vec<u8>>) {
    let path = root.join("invalid.tar");
    fs::write(&path, tar.into_inner().unwrap()).unwrap();
    let dest = root.join("installed");
    let result = unpack(&path, &dest);
    assert!(result.is_err());
    assert!(!dest.exists(), "an early valid entry reached disk");
}

const MANIFEST: &[u8] =
    b"id='example.test'\nversion='0.1.0'\napi={major=0,minor=1}\nassets=['asset']\n";

#[test]
fn checks_every_entry_before_creating_any_output() {
    let temp = tempfile::tempdir().unwrap();
    use tar::EntryType::{Link, Regular, Symlink};
    for (name, kind) in [
        (b"../asset".as_slice(), Regular),
        (b"/asset", Regular),
        (b"asset", Symlink),
        (b"asset", Link),
        (b"asset", Regular),
        (b"undeclared", Regular),
        (b"\xff", Regular),
    ] {
        let mut tar = tar::Builder::new(Vec::new());
        entry(&mut tar, b"package.toml", Regular, MANIFEST);
        entry(&mut tar, b"asset", Regular, b"first valid entry");
        entry(&mut tar, name, kind, b"");
        refuses(temp.path(), tar);
    }
}

#[test]
fn rejects_file_limit_and_declared_data_size_before_writing() {
    let temp = tempfile::tempdir().unwrap();
    let mut tar = tar::Builder::new(Vec::new());
    entry(&mut tar, b"package.toml", tar::EntryType::Regular, MANIFEST);
    for n in 0..noumena_mod_host::package::MAX_FILES {
        entry(
            &mut tar,
            n.to_string().as_bytes(),
            tar::EntryType::Regular,
            b"",
        );
    }
    refuses(temp.path(), tar);
    let mut tar = tar::Builder::new(Vec::new());
    let manifest = b"id='example.test'\nversion='0.1.0'\napi={major=0,minor=1}\ndata=['data']\n";
    entry(&mut tar, b"package.toml", tar::EntryType::Regular, manifest);
    entry(
        &mut tar,
        b"data",
        tar::EntryType::Regular,
        &vec![0; (1 << 20) + 1],
    );
    refuses(temp.path(), tar);
}

#[test]
fn long_utf8_names_round_trip_through_tar_and_the_directory_loader() {
    let root = tempfile::tempdir().unwrap();
    let asset = format!("portraits/{}.toml", "é".repeat(60));
    let manifest = format!(
        "id='example.test'\nversion='0.1.0'\napi={{major=0,minor=1}}\nassets=['{asset}']\n"
    );
    let package = noumena_mod_host::package::Package::from_embedded(&[
        ("package.toml", manifest.as_bytes()),
        (&asset, b"portrait"),
    ])
    .unwrap();
    let archive = root.path().join("guest.tar");
    super::write(&package, &archive).unwrap();
    let installed = unpack(&archive, &root.path().join("installed")).unwrap();
    assert_eq!(installed.fingerprint(), package.fingerprint());
    assert_eq!(installed.file(&asset), Some(b"portrait".as_slice()));
}
