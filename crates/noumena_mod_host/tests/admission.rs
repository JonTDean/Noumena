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
