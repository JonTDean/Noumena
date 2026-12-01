use super::{BASE, BETTER, Fixtures, PackageSet, base, fs};
use noumena_mod_host::package::PackageError;

#[test]
fn malformed_candidate_cannot_change_previous_registry_or_loaded_bytes() {
    let f = Fixtures::new();
    let root = base(&f);
    let active = PackageSet::load(std::slice::from_ref(&root)).unwrap();
    let fp = active.package("test.base").unwrap().fingerprint();
    for data in [
        BASE.repeat(2),
        BASE.replace("test.base:grass'\nkind", "test.other:grass'\nkind"),
        BASE.replace(
            "test.base:plant'\nappearance",
            "test.base:missing'\nappearance",
        ),
        BASE.replace("test.base:art'\nprofile", "test.base:ground'\nprofile"),
        BASE.replace("max_bytes = 40", "max_bytes = 39"),
        BASE.replace("'leaf.png'", "'undeclared.png'"),
    ] {
        fs::write(root.join("data.toml"), data).unwrap();
        assert!(matches!(
            PackageSet::load(std::slice::from_ref(&root)),
            Err(PackageError::Data(..))
        ));
        assert_eq!(active.package("test.base").unwrap().fingerprint(), fp);
        assert_eq!(active.registry().names().count(), 4);
        assert_eq!(
            active.appearance_asset(0),
            Some(b"original asset".as_slice())
        );
    }
}

#[test]
fn rejects_ambiguous_unauthorized_and_wrong_kind_definition_replacements() {
    let f = Fixtures::new();
    let original = base(&f);
    let deps = "assets = ['leaf.png']\ndependencies = { 'test.base' = '*' }";
    for (fields, definition) in [
        ("assets = ['leaf.png']", BETTER.to_owned()),
        (deps, BETTER.replace("test.base:art", "test.base:ground")),
        (deps, BETTER.replace("test.base:art", "test.base:missing")),
    ] {
        let path = f.package("bad", "test.better", fields, &definition);
        fs::write(path.join("leaf.png"), b"replacement").unwrap();
        assert!(matches!(
            PackageSet::load(&[original.clone(), path]),
            Err(PackageError::Data(..))
        ));
    }
    let one = f.package("one", "test.better", deps, BETTER);
    let two = f.package(
        "two",
        "test.second",
        deps,
        &BETTER.replace("test.better:", "test.second:"),
    );
    for path in [&one, &two] {
        fs::write(path.join("leaf.png"), b"replacement").unwrap();
    }
    assert!(matches!(
        PackageSet::load(&[original, one, two]),
        Err(PackageError::Data(..))
    ));
}
