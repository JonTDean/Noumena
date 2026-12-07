use super::project;
use noumena_mod_host::runtime::{CompiledClientMod, SandboxEngine};
use noumena_mod_sdk::{
    Coord, EntityId, SpeciesId,
    schema::{Draw, Instance},
};
use noumena_sim::base_packages;

#[test]
fn field_guide_draws_a_resting_animal_from_the_public_slice() {
    let temp = tempfile::tempdir().unwrap();
    let project = project(temp.path(), "field-guide", &["src/lib.rs", "package.toml"]);
    let set = base_packages(&[project]).unwrap();
    let clients = CompiledClientMod::for_packages(&SandboxEngine::new().unwrap(), &set).unwrap();
    let [(owner, client)] = clients.as_slice() else {
        panic!("expected one client sample")
    };
    let species = SpeciesId(set.registry().id("noumena.base:meadow_grazer").unwrap());
    let appearance = set.registry().species(species).unwrap().appearance;
    let instance = Instance {
        entity: EntityId::new(41).unwrap(),
        species,
        appearance,
        position: Coord { x: 5, y: 7, z: 12 },
        state: vec![1, 1],
    };
    let expected = Draw {
        entity: instance.entity,
        position: instance.position,
        appearance,
        rgba: 0xa6ddffff,
        frame: 2,
    };
    let awake = Instance {
        entity: EntityId::new(42).unwrap(),
        state: vec![1, 0],
        ..instance.clone()
    };
    assert_eq!(
        client
            .invoke_present(owner, "present", 3, &[instance, awake], &[])
            .unwrap(),
        [expected]
    );
}
