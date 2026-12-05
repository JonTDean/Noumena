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
    assert!(
        set.restore_names(&[saved[0].clone(), saved[0].clone()])
            .is_err()
    );
    assert!(set.restore_names(&["gone.mod:name".into()]).is_err());
}
