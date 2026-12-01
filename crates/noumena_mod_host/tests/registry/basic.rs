use noumena_mod_host::package::PackageSet;
use noumena_mod_sdk::schema::{DefinitionKey, DefinitionKind};
use std::fs;

#[test]
fn registry_ids_follow_stable_names_instead_of_declaration_order() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("package.toml"),
        "id = 'test.events'\nversion = '1.0.0'\n\
              api = { major = 0, minor = 1 }\ndata = ['events.toml']",
    )
    .unwrap();
    fs::write(
        root.path().join("events.toml"),
        "[[definitions]]\nid = 'test.events:z'\nkind = 'event'\n\
              [[definitions]]\nid = 'test.events:a'\nkind = 'event'",
    )
    .unwrap();
    let set = PackageSet::load(&[root.path().into()]).unwrap();
    let registry = set.registry();
    let found = registry
        .definitions(&[DefinitionKey::Id(0)], |_| None)
        .unwrap();
    let first = found[0].as_ref().unwrap();
    assert_eq!(first.name, "test.events:a");
    assert_eq!(first.kind, DefinitionKind::Event);
    assert_eq!(registry.id("test.events:z"), Some(1));
}
