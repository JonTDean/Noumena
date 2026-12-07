use noumena_base_rules::profile::{GRASS, GRAZER, GrassProfile, GrazerProfile};
use noumena_mod_sdk::{
    Coord, SpeciesId,
    schema::{Activity, Profile},
};

fn shipped(name: &str) -> Profile {
    let data: toml::Table = toml::from_str(include_str!("../../data/ecology.toml")).unwrap();
    let defs = data["definitions"].as_array().unwrap();
    let profile = &defs
        .iter()
        .find(|d| d["id"].as_str() == Some(name))
        .unwrap()["profile"];
    Profile {
        name: name.to_owned(),
        parameters: profile["parameters"]
            .as_table()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.as_integer().unwrap()))
            .collect(),
    }
}

const SPECIES: SpeciesId = SpeciesId(313);
const SITE: Coord = Coord { x: 10, y: 20, z: 3 };

#[test]
fn grazers_rest_until_recovered_and_die_on_the_starvation_boundary() {
    let p = GrazerProfile::read(&shipped(GRAZER)).unwrap();
    let mut a = p.founder(SPECIES, SITE, 42, 10);
    assert_eq!(
        (a.hunger, a.age_ticks, a.next_update, a.reproduce_after),
        (128, 42, 53, 564)
    );
    p.account(&mut a, 394);
    assert!(p.resting(&mut a));
    p.account(&mut a, 489);
    assert_eq!(a.fatigue, 4);
    assert!(p.resting(&mut a));
    p.account(&mut a, 490);
    assert!(!p.resting(&mut a));
    assert_eq!(a.activity, Activity::Wandering);
    a.hunger = 1535;
    assert!(!p.dead(&a));
    p.account(&mut a, 491);
    assert!(p.dead(&a));
}

#[test]
fn meals_and_births_use_the_species_profile() {
    let mut p = GrazerProfile::read(&shipped(GRAZER)).unwrap();
    p.offspring_hunger = 72;
    let mut a = p.founder(SPECIES, SITE, 0, 0);
    a.hunger = 129;
    assert_eq!(p.bite(&a), 5);
    p.feed(&mut a, 5);
    a.age_ticks = 512;
    assert!(!p.can_breed(&a, 3, 512));
    assert!(p.can_breed(&a, 4, 512));
    a.next_update = p.deadline(512, false);
    let young = p.breed(&mut a, 512);
    assert_eq!(
        (
            young.species,
            young.position,
            young.hunger,
            young.next_update
        ),
        (SPECIES, SITE, 72, 576)
    );
    assert_eq!(
        (a.hunger, a.reproduce_after, young.reproduce_after),
        (128, 1280, 1280)
    );
}

#[test]
fn grass_grazed_after_full_growth_carries_only_unspent_credit() {
    let mut p = GrassProfile::read(&shipped(GRASS)).unwrap();
    p.offspring_biomass = 3;
    let mut plant = p.offspring(SPECIES, SITE, 0, 500);
    p.account(&mut plant, 131);
    assert_eq!((plant.biomass, plant.growth_remainder), (32, 0));
    assert_eq!(p.consume(&mut plant, 4, 132), 4);
    p.account(&mut plant, 135);
    assert_eq!(
        (plant.biomass, plant.age_ticks, plant.growth_remainder),
        (28, 135, 3)
    );
    assert_eq!(p.consume(&mut plant, 40, 136), 29);
    assert_eq!(p.consume(&mut plant, 1, 140), 0);
    assert_eq!(plant.last_accounted, 136);
    assert_eq!(plant.species, SPECIES);
}

#[test]
fn deadlines_and_wander_keep_the_seeded_v0_2_phases() {
    use noumena_base_rules::wander;
    use noumena_mod_sdk::EntityId;
    let grass = GrassProfile::read(&shipped(GRASS)).unwrap();
    let home = Coord { x: 33, y: 65, z: 5 };
    assert_eq!(grass.deadline(home, 42, 0), 57);
    assert_eq!(grass.deadline(home, 42, 57), 121);
    assert_eq!(grass.deadline(home, 42, u64::MAX - 1), u64::MAX);
    let at = Coord { x: 31, ..home };
    assert_eq!(
        wander(42, EntityId::new(17).unwrap(), at, 63),
        0xa584_dd16_51a3_e0b3
    );
}
