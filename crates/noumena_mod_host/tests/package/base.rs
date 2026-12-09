use noumena_mod_host::package::{PackageSet, Phase};
use noumena_mod_sdk::schema::{DefinitionKey, DefinitionKind, SchemaKind, SpeciesDefinition};
use serde::Deserialize;
use std::path::{Path, PathBuf};

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base")
}

#[test]
fn base_package_preserves_v02_materials_and_ecology_defaults() {
    let set = PackageSet::load(&[base()]).unwrap();
    assert_eq!(set.package_order(), ["noumena.base"]);
    let expected_sys = [
        ("noumena.base:plants", Phase::Plants),
        ("noumena.base:animals", Phase::Animals),
        ("noumena.base:pawns", Phase::Pawns),
        ("noumena.base:jobs", Phase::Pawns),
        ("noumena.base:settlement", Phase::Settlement),
        ("noumena.base:events", Phase::Events),
        ("noumena.base:worlds", Phase::Worlds),
        ("noumena.base:factions", Phase::Factions),
    ];
    assert_eq!(set.systems(), expected_sys.map(|(id, _)| id.to_owned()));
    for (id, phase) in expected_sys {
        assert_eq!(set.system(id).unwrap().phase, phase);
    }
    assert!(set.registry().ui_extensions().count() >= 2);
    assert!(
        set.appearance_catalog()
            .unwrap()
            .values()
            .any(|a| a.character.is_some())
    );
    let registry = set.registry();
    let expected = [
        ("air", "Air", [0, 0, 0], 0),
        ("granite", "Granite", [138, 128, 122], 8),
        ("basalt", "Basalt", [70, 72, 78], 9),
        ("limestone", "Limestone", [196, 189, 166], 5),
        ("sandstone", "Sandstone", [201, 160, 106], 4),
        ("soil", "Soil", [112, 84, 56], 2),
        ("clay", "Clay", [160, 104, 80], 2),
        ("sand", "Sand", [222, 205, 150], 1),
        ("grass", "Grass", [92, 140, 64], 2),
        ("snow", "Snow", [236, 240, 246], 1),
        ("gravel", "Gravel", [150, 146, 140], 3),
        ("coal_ore", "Coal ore", [52, 50, 52], 6),
        ("iron_ore", "Iron ore", [150, 98, 74], 7),
        ("copper_ore", "Copper ore", [92, 150, 128], 7),
    ];
    assert_eq!(registry.materials().count(), expected.len());
    for (id, name, color, hardness) in expected {
        let value = registry.material(&format!("noumena.base:{id}")).unwrap();
        assert_eq!(
            (value.name.as_str(), value.color, value.hardness),
            (name, color, hardness)
        );
        assert_eq!((value.solid, value.permeable), (id != "air", id == "air"));
    }
    let ecology = registry.ecology("noumena.base:ecology").unwrap();
    assert_eq!(
        (
            ecology.habitat_side,
            ecology.initial_plants,
            ecology.initial_animals,
            ecology.plants_per_chunk,
            ecology.animals_per_chunk
        ),
        (32, 96, 16, 256, 32)
    );
    let [grass, grazer] = species(&set);
    assert_eq!(grass.schema.kind, SchemaKind::Plant);
    assert_eq!(grazer.schema.kind, SchemaKind::Animal);
    assert_eq!(grass.profile.name, "noumena.base:meadow_grass");
    assert_eq!(grazer.profile.name, "noumena.base:meadow_grazer");
    let parameters = |species: &SpeciesDefinition| {
        species
            .profile
            .parameters
            .iter()
            .cloned()
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let grass = parameters(&grass);
    assert_eq!(
        [
            grass["plant_interval"],
            grass["growth_ticks"],
            grass["mature_biomass"],
            grass["lifespan"]
        ],
        [64, 4, 32, 6144]
    );
    let grazer = parameters(&grazer);
    assert_eq!(
        [
            grazer["lifespan"],
            grazer["starvation_hunger"],
            grazer["forage_hunger"],
            grazer["rest_fatigue"],
            grazer["reproduction_interval"],
            grazer["active_interval"],
            grazer["background_interval"]
        ],
        [4608, 1536, 128, 384, 768, 4, 64]
    );
}

fn species(set: &PackageSet) -> [SpeciesDefinition; 2] {
    ["noumena.base:meadow_grass", "noumena.base:meadow_grazer"].map(|name| {
        let out = set
            .registry()
            .definitions(&[DefinitionKey::Name(name.into())], |_| None)
            .unwrap();
        let Some(DefinitionKind::Species(value)) = out.into_iter().next().flatten().map(|d| d.kind)
        else {
            panic!("base species {name}")
        };
        value
    })
}

#[derive(Debug, Deserialize)]
struct Geometry {
    quad: Vec<Quad>,
}

#[derive(Debug, Deserialize)]
struct Quad {
    bounds: [f32; 4],
    rgba: [u8; 4],
    depleted_top: Option<f32>,
    resting_bottom: Option<f32>,
}

#[test]
fn base_presentation_reproduces_v02_draw_geometry() {
    let set = PackageSet::load(&[base()]).unwrap();
    let [grass, grazer] = species(&set);
    let assets = [grass, grazer].map(|species| {
        toml::from_slice::<Geometry>(set.appearance_asset(species.appearance).unwrap()).unwrap()
    });
    let [grass, grazer] = assets.map(|geometry| {
        geometry
            .quad
            .into_iter()
            .map(|quad| {
                (
                    quad.bounds,
                    quad.rgba,
                    quad.depleted_top,
                    quad.resting_bottom,
                )
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(
        grass,
        [
            ([0.18, 0.58, 0.82, 0.84], [37, 64, 27, 255], None, None),
            (
                [0.19, 0.13 + 0.12, 0.34, 0.64],
                [164, 192, 68, 255],
                Some(0.54 + 0.12),
                None
            ),
            (
                [0.42, 0.13, 0.58, 0.73],
                [220, 224, 104, 255],
                Some(0.54),
                None
            ),
            (
                [0.67, 0.13 + 0.10, 0.82, 0.66],
                [180, 201, 73, 255],
                Some(0.54 + 0.10),
                None
            ),
        ]
    );
    assert_eq!(
        grazer,
        [
            (
                [0.20, 0.48, 0.34, 0.90],
                [74, 43, 31, 255],
                None,
                Some(0.69)
            ),
            (
                [0.57, 0.48, 0.70, 0.90],
                [74, 43, 31, 255],
                None,
                Some(0.69)
            ),
            ([0.10, 0.31, 0.73, 0.65], [168, 87, 50, 255], None, None),
            ([0.14, 0.29, 0.56, 0.42], [237, 187, 117, 255], None, None),
            ([0.63, 0.18, 0.89, 0.49], [251, 217, 162, 255], None, None),
            ([0.74, 0.24, 0.82, 0.32], [55, 41, 32, 255], None, None),
        ]
    );
}
