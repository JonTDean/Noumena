use crate::profile::{GRASS, GRAZER, GrassProfile, GrazerProfile};
use noumena_mod_sdk::schema::{DefinitionKey, DefinitionKind, SchemaKind};
use noumena_mod_sdk::{FaultCode, HostError, HostResult, PlanHost};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Captured from the public registry at initialization. Rebuilt against the candidate on migration.
#[derive(Default, Serialize, Deserialize)]
pub struct Catalog {
    pub plants: BTreeSet<u32>,
    pub animals: BTreeSet<u32>,
    pub grass: BTreeMap<u32, GrassProfile>,
    pub grazers: BTreeMap<u32, GrazerProfile>,
}

impl Catalog {
    pub fn discover(host: &dyn PlanHost) -> HostResult<Self> {
        let count = host.world_metadata()?.definitions;
        let mut catalog = Self::default();
        for start in (0..count).step_by(128) {
            let keys: Vec<_> = (start..count.min(start.saturating_add(128)))
                .map(DefinitionKey::Id)
                .collect();
            for definition in host.definitions(&keys)?.into_iter().flatten() {
                match definition.kind {
                    DefinitionKind::Component(schema) if schema.kind == SchemaKind::Plant => {
                        catalog.plants.insert(definition.id);
                    }
                    DefinitionKind::Component(schema) if schema.kind == SchemaKind::Animal => {
                        catalog.animals.insert(definition.id);
                    }
                    DefinitionKind::Species(s)
                        if s.schema.kind == SchemaKind::Plant && s.profile.name == GRASS =>
                    {
                        catalog
                            .grass
                            .insert(s.species.0, GrassProfile::read(&s.profile)?);
                    }
                    DefinitionKind::Species(s)
                        if s.schema.kind == SchemaKind::Animal && s.profile.name == GRAZER =>
                    {
                        catalog
                            .grazers
                            .insert(s.species.0, GrazerProfile::read(&s.profile)?);
                    }
                    _ => {}
                }
            }
        }
        Ok(catalog)
    }

    pub fn state(&self) -> HostResult<Vec<u8>> {
        postcard::to_stdvec(self).map_err(|e| HostError::new(FaultCode::Malformed, e.to_string()))
    }

    pub fn read(bytes: &[u8]) -> HostResult<Self> {
        let (catalog, rest) = postcard::take_from_bytes(bytes)
            .map_err(|e| HostError::new(FaultCode::Malformed, e.to_string()))?;
        if !rest.is_empty() {
            return Err(HostError::new(
                FaultCode::Malformed,
                "trailing base profile data",
            ));
        }
        Ok(catalog)
    }
}
