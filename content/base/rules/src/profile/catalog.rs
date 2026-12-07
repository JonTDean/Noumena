use crate::profile::{GRASS, GRAZER, GrassProfile, GrazerProfile};
use noumena_mod_sdk::schema::{DefinitionKey, DefinitionKind, SchemaKind};
use noumena_mod_sdk::{FaultCode, HostError, HostResult, PlanHost};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Captured from the public registry at initialization. Rebuilt against the candidate on migration.
#[derive(Default, Serialize, Deserialize)]
pub struct Catalog {
    /// All species-bound schemas contribute to occupancy and chunk capacities.
    pub plants: BTreeSet<u32>,
    pub animals: BTreeSet<u32>,
    /// Schemas with at least one species following the respective base policy.
    pub grass_components: BTreeSet<u32>,
    pub grazer_components: BTreeSet<u32>,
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
                let DefinitionKind::Species(s) = definition.kind else {
                    continue;
                };
                match s.schema.kind {
                    SchemaKind::Plant => {
                        catalog.plants.insert(s.component.0);
                        if s.profile.name == GRASS {
                            catalog.grass_components.insert(s.component.0);
                            catalog
                                .grass
                                .insert(s.species.0, GrassProfile::read(&s.profile)?);
                        }
                    }
                    SchemaKind::Animal => {
                        catalog.animals.insert(s.component.0);
                        if s.profile.name == GRAZER {
                            catalog.grazer_components.insert(s.component.0);
                            catalog.grazers.insert(
                                s.species.0,
                                GrazerProfile::read(&s.profile).map_err(|e| {
                                    HostError::new(
                                        e.code,
                                        format!("{}: {}", definition.name, e.message),
                                    )
                                })?,
                            );
                        }
                    }
                    SchemaKind::Opaque => {}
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
