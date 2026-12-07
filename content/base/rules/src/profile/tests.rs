use super::*;
use noumena_mod_sdk::FaultCode;

/// The profile the base package gives the species `id`.
fn shipped(id: &str) -> Profile {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/ecology.toml");
    let data: toml::Table = toml::from_str(&std::fs::read_to_string(path).expect("data"))
        .expect("the base package's ecology data");
    let definitions = data["definitions"].as_array().expect("definitions");
    let species = definitions.iter().find(|d| d["id"].as_str() == Some(id));
    let profile = species.expect("the species")["profile"]
        .as_table()
        .expect("a profile");
    let parameters = profile["parameters"].as_table().expect("parameters");
    Profile {
        name: profile["name"].as_str().expect("a name").to_owned(),
        parameters: (parameters.iter())
            .map(|(name, value)| (name.clone(), value.as_integer().expect("an integer")))
            .collect(),
    }
}

fn set(mut profile: Profile, name: &str, value: Option<i64>) -> Profile {
    profile.parameters.retain(|(n, _)| n != name);
    profile
        .parameters
        .extend(value.map(|v| (name.to_owned(), v)));
    profile
}

/// The error `read` gives, which must be `Malformed`.
fn malformed<T: std::fmt::Debug>(read: HostResult<T>) -> String {
    let error = read.expect_err("a malformed profile");
    assert_eq!(error.code, FaultCode::Malformed, "{}", error.message);
    error.message
}

#[test]
fn the_shipped_profiles_read_as_v0_2s_rules() {
    let n16 = |n| NonZeroU16::new(n).unwrap();
    let n32 = |n| NonZeroU32::new(n).unwrap();
    let grass = GrassProfile::read(&shipped(GRASS)).expect("grass");
    let expected = GrassProfile {
        plant_interval: n16(64),
        growth_ticks: n16(4),
        mature_biomass: n16(32),
        lifespan: n32(6144),
        offspring_biomass: 1,
    };
    assert_eq!(grass, expected);
    let grazer = GrazerProfile::read(&shipped(GRAZER)).expect("grazer");
    let expected = GrazerProfile {
        founder_hunger: 128,
        founder_age_period: n32(2048),
        founder_reproduction_minimum: 512,
        founder_reproduction_period: n32(512),
        active_interval: n32(4),
        background_interval: n32(64),
        lifespan: n32(4608),
        starvation_hunger: n32(1536),
        forage_hunger: 128,
        food_radius: 8,
        path_node_budget: 2048,
        hunger_per_biomass: n32(32),
        meal_maximum: n16(16),
        rest_fatigue: n32(384),
        rest_recovery_rate: n32(4),
        reproduction_meal: 4,
        reproduction_age: 512,
        reproduction_hunger_maximum: 64,
        reproduction_fatigue_maximum: 256,
        reproduction_interval: 768,
        reproduction_hunger_cost: 128,
        offspring_hunger: 64,
    };
    assert_eq!(grazer, expected);
}

#[test]
fn a_profile_must_be_the_one_read() {
    let message = malformed(GrassProfile::read(&shipped(GRAZER)));
    assert_eq!(message, format!("profile {GRAZER} is not {GRASS}"));
    malformed(GrazerProfile::read(&shipped(GRASS)));
}

#[test]
fn a_parameter_missing_unknown_out_of_range_or_zero_is_malformed() {
    let grass = || shipped(GRASS);
    let cases = [
        ("growth_ticks", None, "is missing"),
        ("growth_tick", Some(4), "is unknown"),
        ("plant_interval", Some(65_536), "is out of range"),
        ("offspring_biomass", Some(-1), "is out of range"),
        ("lifespan", Some(0), "must be positive"),
        ("offspring_biomass", Some(33), "exceeds mature_biomass"),
    ];
    for (name, value, why) in cases {
        let message = malformed(GrassProfile::read(&set(grass(), name, value)));
        assert_eq!(message, format!("{GRASS} parameter {name} {why}"));
    }
    // At the edge: as much as a new plant may start with, and the most a grass may live.
    let full = set(grass(), "offspring_biomass", Some(32));
    let oldest = set(full, "lifespan", Some(i64::from(u32::MAX)));
    assert!(GrassProfile::read(&oldest).is_ok());
    let grazer = || shipped(GRAZER);
    for (name, value) in [
        ("food_radius", 256),
        ("meal_maximum", 0),
        ("rest_recovery_rate", 0),
    ] {
        malformed(GrazerProfile::read(&set(grazer(), name, Some(value))));
    }
    let message = malformed(GrazerProfile::read(&set(
        grazer(),
        "offspring_hunger",
        None,
    )));
    assert!(
        message.ends_with("offspring_hunger is missing"),
        "{message}"
    );
}

#[test]
fn catalog_state_keeps_full_registry_ids_and_rejects_trailing_bytes() {
    let mut catalog = Catalog::default();
    catalog.plants.insert(551);
    catalog
        .grass
        .insert(683, GrassProfile::read(&shipped(GRASS)).unwrap());
    let mut bytes = catalog.state().unwrap();
    let decoded = Catalog::read(&bytes).unwrap();
    assert_eq!(decoded.plants, catalog.plants);
    assert_eq!(decoded.grass, catalog.grass);
    bytes.push(0);
    assert_eq!(
        Catalog::read(&bytes).err().unwrap().code,
        FaultCode::Malformed
    );
}

#[test]
fn grazer_rejects_path_budgets_above_the_public_search_limit() {
    let cap = noumena_mod_sdk::abi::MAX_PATH_NODES as i64;
    let profile = |nodes| set(shipped(GRAZER), "path_node_budget", Some(nodes));
    assert!(GrazerProfile::read(&profile(cap)).is_ok());
    let message = malformed(GrazerProfile::read(&profile(cap + 1)));
    assert!(message.contains("path_node_budget") && message.contains(&cap.to_string()));
}
