use super::{Entry, Registry, Value};
use noumena_mod_sdk::{
    FaultCode, HostError, HostResult,
    abi::{MAX_CALL_BYTES, MAX_RECORDS},
    schema::{Definition, DefinitionKey, DefinitionKind},
};

impl Registry {
    /// Resolve SDK lookups in request order using the current world's material table.
    /// Unmapped materials and host-only ecology configs produce an absent result.
    pub fn definitions(
        &self,
        keys: &[DefinitionKey],
        packed_index: impl Fn(&str) -> Option<u16>,
    ) -> HostResult<Vec<Option<Definition>>> {
        if keys.len() > MAX_RECORDS {
            return Err(HostError::new(FaultCode::Limit, "definition keys"));
        }
        let mut input = 8;
        let mut output = 8;
        let mut results = Vec::with_capacity(keys.len());
        let budget = |reason| HostError::new(FaultCode::Limit, reason);
        for key in keys {
            let id = match key {
                DefinitionKey::Id(id) => {
                    input += 8;
                    Some(*id)
                }
                DefinitionKey::Name(name) => {
                    input += 16 + name.len();
                    self.id(name)
                }
            };
            if input > MAX_CALL_BYTES {
                return Err(budget("definition input bytes"));
            }
            let entry = id.and_then(|id| self.entries.get(id as usize).map(|entry| (id, entry)));
            output += entry.map_or(1, |(_, entry)| entry.output_bytes());
            if output > MAX_CALL_BYTES {
                return Err(budget("definition output bytes"));
            }
            results.push(entry.and_then(|(id, entry)| entry.definition(id, &packed_index)));
        }
        Ok(results)
    }
}

impl Entry {
    fn definition(
        &self,
        id: u32,
        packed_index: &impl Fn(&str) -> Option<u16>,
    ) -> Option<Definition> {
        let kind = match &self.value {
            Value::Public(kind) => kind.clone(),
            Value::Appearance(path) => DefinitionKind::Appearance {
                asset: format!("{}:{path}", self.provider),
            },
            Value::Material(_) => DefinitionKind::Material {
                packed_index: packed_index(&self.name).filter(|&i| i < 4096)?,
            },
            Value::Ecology(_) | Value::UiExtension(_) => return None,
        };
        Some(Definition {
            id,
            name: self.name.clone(),
            kind,
        })
    }

    fn output_bytes(&self) -> usize {
        // Charge fixed records, string lengths and the variable profile parameter list.
        let fixed = 64 + self.name.len();
        match &self.value {
            Value::Public(DefinitionKind::Species(species)) => {
                fixed
                    + species.profile.name.len()
                    + species
                        .profile
                        .parameters
                        .iter()
                        .map(|(key, _)| 16 + key.len())
                        .sum::<usize>()
            }
            Value::Appearance(path) => fixed + self.provider.len() + 1 + path.len(),
            Value::Ecology(_) | Value::UiExtension(_) => 1,
            _ => fixed,
        }
    }
}
