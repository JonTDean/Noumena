use super::*;

#[test]
fn saved_ids_remap_all_species_references_and_append_sorted_names() {
    let f = Fixtures::new();
    let mut set = PackageSet::load(&[base(&f)]).unwrap();
    let saved = ["test.base:plant", "test.base:grass"].map(str::to_owned);
    set.restore_names(&saved).unwrap();
    let reg = set.registry();
    assert_eq!(
        reg.names().collect::<Vec<_>>(),
        [
            "test.base:plant",
            "test.base:grass",
            "test.base:art",
            "test.base:ground"
        ]
    );
    let grass = reg.species(noumena_mod_sdk::SpeciesId(1)).unwrap();
    assert_eq!(
        (grass.species.0, grass.component.0, grass.appearance),
        (1, 0, 2)
    );
    // Wire IDs follow stable names in the matching client catalog regardless of saved order.
    assert_eq!(reg.presentation_ids(grass.species), Some((1, 0)));
    assert!(
        set.restore_names(&[saved[0].clone(), saved[0].clone()])
            .is_err()
    );
    assert!(set.restore_names(&["gone.mod:name".into()]).is_err());
}

#[test]
fn content_changes_require_both_version_precedence_and_a_schema_migration() {
    let f = Fixtures::new();
    let path = base(&f);
    let set = PackageSet::load(std::slice::from_ref(&path)).unwrap();
    let package = set.packages().next().unwrap();
    let saved = noumena_save::mods::Package {
        id: "test.base".into(),
        version: "1.0.0".into(),
        content: package.fingerprint(),
        state_schema: 1,
        state: Some(vec![1, 2, 3]),
    };
    let admit = |set: &PackageSet| set.admit_saved_packages(std::slice::from_ref(&saved));
    assert!(admit(&set).unwrap().is_empty());
    let manifest = path.join("package.toml");
    let original = fs::read_to_string(&manifest).unwrap();
    for (version, schema, accepted) in [
        ("1.0.0", 1, false),
        ("1.0.1", 1, false),
        ("1.0.0+patch", 2, false),
        ("1.0.1", 2, true),
    ] {
        fs::write(
            &manifest,
            format!(
                "state_schema = {schema}\n{}",
                original.replace("1.0.0", version)
            ),
        )
        .unwrap();
        let changed = PackageSet::load(std::slice::from_ref(&path)).unwrap();
        assert_eq!(admit(&changed).is_ok(), accepted, "{version}/{schema}");
    }
    assert!(admit(&PackageSet::load(&[]).unwrap()).is_err());
}

#[test]
fn presentation_catalog_checks_geometry_before_it_can_reach_the_mesh() {
    let f = Fixtures::new();
    let root = base(&f);
    let quad = "[[quad]]\nbounds=[0.1,0.2,0.8,0.9]\nrgba=[255,0,255,255]\n";
    for bytes in [
        vec![b' '; (16 << 10) + 1],
        quad.repeat(17).into_bytes(),
        quad.replace("0.2", "nan").into_bytes(),
        quad.replace("0.8", "1.1").into_bytes(),
    ] {
        fs::write(root.join("leaf.png"), bytes).unwrap();
        let set = PackageSet::load(std::slice::from_ref(&root)).unwrap();
        assert!(set.appearance_catalog().is_err());
    }
    fs::write(root.join("leaf.png"), quad).unwrap();
    let mut set = PackageSet::load(&[root]).unwrap();
    set.restore_names(&["test.base:plant".into()]).unwrap();
    assert_ne!(set.registry().id("test.base:art"), Some(0));
    assert_eq!(
        set.appearance_catalog().unwrap()[&0].quad[0].rgba,
        [255, 0, 255, 255]
    );
}
