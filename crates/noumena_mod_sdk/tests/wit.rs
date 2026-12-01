use std::{collections::BTreeSet, path::Path};
use wit_parser::{Resolve, Type, WorldItem};

#[test]
fn worlds_have_disjoint_services_and_scalar_exports() {
    let mut resolve = Resolve::default();
    let (package, _) = resolve
        .push_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wit/api"))
        .unwrap();
    assert_eq!(
        resolve.packages[package].name.to_string(),
        "noumena:api@0.1.0"
    );
    for (name, service, exports) in [
        (
            "server-mod",
            "server",
            &["initialize", "plan", "run-system", "migrate-state"][..],
        ),
        ("client-mod", "client", &["present"][..]),
    ] {
        let id = resolve.select_world(&[package], Some(name)).unwrap();
        let world = &resolve.worlds[id];
        let mut has_service = false;
        for (key, item) in &world.imports {
            if let WorldItem::Interface { id, .. } = item {
                let interface = &resolve.interfaces[*id];
                assert_eq!(
                    interface.package,
                    Some(package),
                    "foreign import {}",
                    resolve.name_world_key(key)
                );
                let name = interface.name.as_deref().unwrap();
                assert!(
                    ["types", service].contains(&name),
                    "unexpected interface {name}"
                );
                has_service |= name == service;
            } else {
                assert!(
                    matches!(item, WorldItem::Type { .. }),
                    "unexpected freestanding import"
                );
            }
        }
        assert!(has_service);
        let mut names = BTreeSet::new();
        for item in world.exports.values() {
            let WorldItem::Function(f) = item else {
                panic!("unexpected export")
            };
            assert_eq!(f.result, Some(Type::U32));
            names.insert(f.name.as_str());
        }
        assert_eq!(names, exports.iter().copied().collect());
    }
}

#[test]
fn spatial_cursor_is_optional_and_component_cursor_remains_scalar() {
    use wit_parser::TypeDefKind;
    let mut resolve = Resolve::default();
    let (package, _) = resolve
        .push_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wit/api"))
        .unwrap();
    let types = &resolve.interfaces[resolve.packages[package].interfaces["types"]].types;
    let after = |name: &str| {
        let TypeDefKind::Record(record) = &resolve.types[types[name]].kind else {
            panic!("expected {name} record")
        };
        record
            .fields
            .iter()
            .find(|field| field.name == "after")
            .unwrap()
            .ty
    };
    assert_eq!(after("query"), Type::U64);
    let Type::Id(id) = after("spatial-query") else {
        panic!("expected optional spatial cursor")
    };
    assert!(matches!(
        resolve.types[id].kind,
        TypeDefKind::Option(Type::U64)
    ));
}
