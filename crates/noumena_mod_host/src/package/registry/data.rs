pub(in crate::package) mod appearance;
pub(in crate::package) mod character_schema;
pub(in crate::package) mod ui_schema;
use crate::package::{
    Package, PackageError,
    manifest::{identifier, stable_name},
};
use noumena_mod_sdk::abi::MAX_CALL_BYTES;
use noumena_mod_sdk::schema::{Profile, Schema, SchemaKind};
use serde::Deserialize;
use std::collections::BTreeMap;
use ui_schema::UiExtensionDef;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DataFile {
    #[serde(default)]
    pub definitions: Vec<Record>,
}

#[derive(Debug, Deserialize)]
pub(in crate::package) struct Record {
    pub(super) id: String,
    pub(super) replaces: Option<String>,
    #[serde(flatten)]
    pub(super) kind: DeclaredKind,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub(super) enum DeclaredKind {
    Material {
        material: Material,
    },
    Ecology {
        config: EcologyConfig,
    },
    Appearance {
        asset: String,
    },
    Component {
        schema: SchemaData,
    },
    Species {
        component: String,
        appearance: String,
        profile: ProfileData,
    },
    Event,
    UiExtension {
        extension: UiExtensionDef,
    },
}

/// A material's static properties. The world assigns its own packed terrain index.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub name: String,
    pub color: [u8; 3],
    pub solid: bool,
    pub hardness: u8,
    pub permeable: bool,
}

/// Named defaults for habitat generation and per-chunk capacity.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EcologyConfig {
    pub habitat_side: u16,
    pub initial_plants: u32,
    pub initial_animals: u32,
    pub plants_per_chunk: u16,
    pub animals_per_chunk: u16,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SchemaData {
    #[serde(deserialize_with = "schema_kind")]
    kind: SchemaKind,
    version: u32,
    max_bytes: u32,
}

impl SchemaData {
    pub fn schema(&self) -> Schema {
        Schema {
            kind: self.kind,
            version: self.version,
            max_bytes: self.max_bytes,
        }
    }
}

fn schema_kind<'de, D: serde::Deserializer<'de>>(decoder: D) -> Result<SchemaKind, D::Error> {
    use serde::de::Error;
    match String::deserialize(decoder)?.as_str() {
        "plant" => Ok(SchemaKind::Plant),
        "animal" => Ok(SchemaKind::Animal),
        "opaque" => Ok(SchemaKind::Opaque),
        other => Err(D::Error::unknown_variant(
            other,
            &["plant", "animal", "opaque"],
        )),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProfileData {
    pub name: String,
    #[serde(default)]
    pub parameters: BTreeMap<String, i64>,
}

impl ProfileData {
    pub fn profile(&self) -> Profile {
        Profile {
            name: self.name.clone(),
            parameters: self
                .parameters
                .iter()
                .map(|(key, value)| (key.clone(), *value))
                .collect(),
        }
    }
}

fn validate(record: &Record, package: &Package) -> Result<(), PackageError> {
    let problem = match &record.kind {
        DeclaredKind::Material { material } if material.name.trim().is_empty() => {
            Some("empty material name")
        }
        DeclaredKind::Ecology { config } if !(1..=512).contains(&config.habitat_side) => {
            Some("habitat side outside 1..=512")
        }
        DeclaredKind::Appearance { asset } if !package.manifest().assets.contains(asset) => {
            Some("appearance asset is not declared")
        }
        DeclaredKind::Component { .. } | DeclaredKind::Event if record.replaces.is_some() => {
            Some("schema namespace owns the declaration")
        }
        DeclaredKind::Component { schema } => {
            let schema = schema.schema();
            let valid = match schema.kind {
                SchemaKind::Plant => schema.version == 1 && schema.max_bytes == 40,
                SchemaKind::Animal => schema.version == 1 && schema.max_bytes == 61,
                SchemaKind::Opaque => {
                    schema.version > 0
                        && (1..=MAX_CALL_BYTES).contains(&(schema.max_bytes as usize))
                }
            };
            (!valid).then_some("invalid component schema version or size")
        }
        DeclaredKind::Species {
            component,
            appearance,
            ..
        } if stable_name(component).is_none() || stable_name(appearance).is_none() => {
            Some("invalid species component or appearance name")
        }
        DeclaredKind::Species { profile, .. }
            if stable_name(&profile.name).is_none()
                || !profile.parameters.keys().all(|name| identifier(name)) =>
        {
            Some("invalid profile or parameter name")
        }
        DeclaredKind::UiExtension { extension } => extension.validate(),
        _ => None,
    };
    problem.map_or(Ok(()), |reason| Err(invalid(&record.id, reason)))
}

pub(in crate::package) fn parse(
    package: &Package,
) -> Result<BTreeMap<String, Record>, PackageError> {
    let manifest = package.manifest();
    let mut entries = BTreeMap::new();
    for path in &manifest.data {
        let bytes = package.file(path).expect("validated manifest data path");
        let file: DataFile = toml::from_slice(bytes)
            .map_err(|e| invalid(&format!("{}:{path}", manifest.id), &e.to_string()))?;
        for record in file.definitions {
            let id = record.id.clone();
            if !stable_name(&id).is_some_and(|(owner, _)| owner == manifest.id) {
                return Err(invalid(&id, "outside package namespace"));
            }
            validate(&record, package)?;
            if entries.insert(id.clone(), record).is_some() {
                return Err(invalid(&id, "duplicate definition ID"));
            }
        }
    }
    Ok(entries)
}

pub(super) fn invalid(name: &str, reason: &str) -> PackageError {
    PackageError::Data(format!("definition {name}: {reason}"))
}
