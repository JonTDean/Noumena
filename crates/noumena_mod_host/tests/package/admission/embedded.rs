use noumena_mod_host::package::PackageSet;

#[test]
fn embedded_files_use_the_same_validation_and_fingerprint_as_disk() {
    let base = || std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let disk = PackageSet::load(&[base()]).unwrap();
    let package = disk.package("noumena.base").unwrap();
    let files: Vec<_> = package.files().collect();
    let set = PackageSet::with_embedded(&files, &[]).unwrap();
    assert_eq!(
        set.package("noumena.base").unwrap().fingerprint(),
        package.fingerprint()
    );
    assert!(set.registry().names().eq(disk.registry().names()));
    assert_eq!(set.systems(), disk.systems());

    let invalid = b"id = 'bad.base'\nversion = '1.0.0'\napi = { major = 0, minor = 1 }\ndata = ['../data.toml']\n";
    let traversing = [
        ("package.toml", invalid.as_slice()),
        ("../data.toml", b"".as_slice()),
    ];
    assert!(matches!(
        PackageSet::with_embedded(&traversing, &[]),
        Err(noumena_mod_host::package::PackageError::Path(_))
    ));
    assert!(PackageSet::with_embedded(&files, &[base()]).is_err());
}
