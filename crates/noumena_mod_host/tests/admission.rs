use noumena_mod_host::package::{ApiVersion, Manifest};

#[test]
fn validates_manifest_identity_version_and_api() {
    let source = "id = 'test.mod'
version = '1.2.3'
api = { major = 0, minor = 1 }";
    let manifest = Manifest::parse(source.as_bytes()).unwrap();
    assert_eq!(manifest.id, "test.mod");
    assert_eq!(manifest.version.to_string(), "1.2.3");
    assert_eq!(manifest.api, ApiVersion::SUPPORTED);
    for (valid, invalid) in [
        ("test.mod", "testmod"),
        ("1.2.3", "latest"),
        ("minor = 1", "minor = 2"),
    ] {
        assert!(Manifest::parse(source.replace(valid, invalid).as_bytes()).is_err());
    }
}

#[test]
fn admits_declared_files_and_rejects_parent_paths() {
    use noumena_mod_host::package::{PackageError, PackageSet};
    use std::fs;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("package.toml");
    let source = "id = 'test.mod'
version = '1.2.3'
api = { major = 0, minor = 1 }
assets = ['bytes']";
    fs::write(&path, source).unwrap();
    fs::write(root.path().join("bytes"), b"immutable asset").unwrap();
    let paths = [root.path().to_owned()];
    let set = PackageSet::load(&paths).unwrap();
    assert_eq!(
        set.package("test.mod").unwrap().file("bytes"),
        Some(b"immutable asset".as_slice())
    );
    fs::write(&path, source.replace("['bytes']", "['../bytes']")).unwrap();
    assert!(matches!(
        PackageSet::load(&paths),
        Err(PackageError::Path(..))
    ));
}
