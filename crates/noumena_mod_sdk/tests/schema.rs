use noumena_mod_sdk::{
    Coord, EntityId, SpeciesId,
    schema::{Activity, Animal, Plant},
};

#[test]
fn native_schema_payloads_retain_full_species_and_absolute_deadlines() {
    let position = Coord { x: -1, y: 7, z: 0 };
    let plant = Plant {
        species: SpeciesId(0x10002),
        position,
        biomass: 6,
        age_ticks: 123,
        growth_remainder: 5,
        last_accounted: 8,
        next_update: u64::MAX,
    };
    let raw = plant.encode();
    assert_eq!((&raw[..4], raw.len()), (&[2, 0, 1, 0][..], 40));
    assert_eq!(Plant::decode(&raw).unwrap(), plant);
    assert!(Plant::decode(&raw[..39]).is_err());
    let animal = Animal {
        species: SpeciesId(257),
        position,
        hunger: 19,
        fatigue: 30,
        age_ticks: 100,
        reproduce_after: 401,
        activity: Activity::Seeking(EntityId::new(110).unwrap()),
        last_accounted: 112,
        next_update: 118,
    };
    let mut raw = animal.encode().unwrap();
    assert_eq!(raw.len(), 61);
    assert_eq!(Animal::decode(&raw).unwrap(), animal);
    raw[36] = 2;
    assert!(Animal::decode(&raw).is_err());
    raw[36] = 1;
    raw[37..45].fill(0);
    assert!(Animal::decode(&raw).is_err());
    raw[36] = 3;
    assert!(Animal::decode(&raw).is_err());
}

#[cfg(feature = "guest")]
#[test]
fn an_ignored_guest_command_encoding_error_still_faults_the_invocation() {
    use noumena_mod_sdk::{EntityId, FaultCode, Host, abi::Command, guest::bridge::GuestHost};
    let mut host = GuestHost::default();
    let _ = host.submit(&[Command::Despawn {
        entity: EntityId::START,
    }]);
    assert_eq!(host.finish(Ok(())).unwrap_err().code, FaultCode::InvalidId);
}
