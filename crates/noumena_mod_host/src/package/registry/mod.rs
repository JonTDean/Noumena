mod build;
mod data;
mod lookup;

pub use data::appearance::{Appearance, Quad};
pub use data::character_schema::{ProceduralAppearance, SpriteAnimation, SpriteLayer};
pub(super) use data::parse;
pub use data::ui_schema::{UiControlDef, UiExtensionDef, UiSurface};
pub use data::{EcologyConfig, Material};
use noumena_mod_sdk::{
    ComponentId, SpeciesId,
    schema::{DefinitionKind, Schema, SpeciesDefinition},
};
use std::collections::BTreeMap;

/// The immutable definition table for one candidate package set.
#[derive(Clone, Debug)]
pub struct Registry {
    by_name: BTreeMap<String, u32>,
    entries: Vec<Entry>,
    /// Loaded IDs mapped to the matching fresh catalog's stable-name ranks.
    public_ids: Vec<u32>,
}

#[derive(Clone, Debug)]
struct Entry {
    name: String,
    provider: String,
    value: Value,
}

#[derive(Clone, Debug)]
enum Value {
    Public(DefinitionKind),
    Appearance(String),
    Material(Material),
    Ecology(EcologyConfig),
    UiExtension(UiExtensionDef),
}

impl Registry {
    /// Canonical stable names in runtime ID order, suitable for persisting as a name table.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|entry| entry.name.as_str())
    }

    pub fn id(&self, name: &str) -> Option<u32> {
        self.by_name.get(name).copied()
    }

    pub fn name(&self, id: u32) -> Option<&str> {
        self.entries
            .get(id as usize)
            .map(|entry| entry.name.as_str())
    }

    /// The effective provider of a definition, including any explicit override.
    pub fn provider(&self, id: u32) -> Option<&str> {
        self.entries
            .get(id as usize)
            .map(|entry| entry.provider.as_str())
    }

    pub fn material(&self, name: &str) -> Option<&Material> {
        let Value::Material(value) = &self.entries.get(self.id(name)? as usize)?.value else {
            return None;
        };
        Some(value)
    }

    pub fn materials(&self) -> impl Iterator<Item = (&str, &Material)> {
        self.entries.iter().filter_map(|entry| match &entry.value {
            Value::Material(value) => Some((entry.name.as_str(), value)),
            _ => None,
        })
    }

    pub fn ecology(&self, name: &str) -> Option<&EcologyConfig> {
        let Value::Ecology(value) = &self.entries.get(self.id(name)? as usize)?.value else {
            return None;
        };
        Some(value)
    }

    /// All mod-registered UI extensions (panels, overlays, inspectors, and controls).
    pub fn ui_extensions(&self) -> impl Iterator<Item = (&str, &str, &UiExtensionDef)> {
        self.entries.iter().filter_map(|entry| match &entry.value {
            Value::UiExtension(ext) => Some((entry.name.as_str(), entry.provider.as_str(), ext)),
            _ => None,
        })
    }

    /// The package ID and accepted relative asset path for a presentation definition.
    pub fn appearance(&self, id: u32) -> Option<(&str, &str)> {
        let entry = self.entries.get(id as usize)?;
        let Value::Appearance(path) = &entry.value else {
            return None;
        };
        Some((&entry.provider, path))
    }

    /// O(1) lookup of a component schema and its owning package namespace.
    pub fn component(&self, id: ComponentId) -> Option<(&str, Schema)> {
        let entry = self.entries.get(id.0 as usize)?;
        let Value::Public(DefinitionKind::Component(schema)) = &entry.value else {
            return None;
        };
        Some((&entry.provider, schema.clone()))
    }

    /// O(1) lookup of a validated species definition.
    pub fn species(&self, id: SpeciesId) -> Option<&SpeciesDefinition> {
        let entry = self.entries.get(id.0 as usize)?;
        let Value::Public(DefinitionKind::Species(species)) = &entry.value else {
            return None;
        };
        Some(species)
    }

    pub fn presentation_ids(&self, id: SpeciesId) -> Option<(u32, u32)> {
        let species = self.species(id)?;
        Some((
            self.public_ids[id.0 as usize],
            self.public_ids[species.appearance as usize],
        ))
    }

    pub(in crate::package) fn profile_parameters(
        &mut self,
        name: &str,
        values: &[(&str, i64)],
    ) -> Result<(), super::PackageError> {
        let id = self
            .id(name)
            .ok_or_else(|| data::invalid(name, "missing species"))?;
        let Value::Public(DefinitionKind::Species(species)) = &mut self.entries[id as usize].value
        else {
            return Err(data::invalid(name, "not a species"));
        };
        let mut profile = species.profile.clone();
        for &(key, value) in values {
            let parameter = profile
                .parameters
                .iter_mut()
                .find(|(k, _)| k == key)
                .ok_or_else(|| data::invalid(name, &format!("unknown profile parameter {key}")))?;
            parameter.1 = value;
        }
        species.profile = profile;
        Ok(())
    }

    /// Whether `id` names a declared event topic.
    pub fn is_event(&self, id: u32) -> bool {
        matches!(
            self.entries.get(id as usize).map(|e| &e.value),
            Some(Value::Public(DefinitionKind::Event))
        )
    }
}
