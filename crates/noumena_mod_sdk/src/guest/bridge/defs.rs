use super::w;
use crate::{ComponentId, SpeciesId, schema::*};

impl From<w::Schema> for Schema {
    fn from(s: w::Schema) -> Self {
        let kind = match s.kind {
            w::SchemaKind::Plant => SchemaKind::Plant,
            w::SchemaKind::Animal => SchemaKind::Animal,
            w::SchemaKind::Opaque => SchemaKind::Opaque,
        };
        Self {
            kind,
            version: s.version,
            max_bytes: s.max_bytes,
        }
    }
}
impl From<w::Definition> for Definition {
    fn from(d: w::Definition) -> Self {
        let kind = match d.kind {
            w::DefinitionKind::Species(s) => DefinitionKind::Species(SpeciesDefinition {
                species: SpeciesId(s.species),
                component: ComponentId(s.component),
                schema: s.schema.into(),
                profile: Profile {
                    name: s.profile.name,
                    parameters: s.profile.parameters,
                },
                appearance: s.appearance,
            }),
            w::DefinitionKind::Appearance(asset) => DefinitionKind::Appearance { asset },
            w::DefinitionKind::Material(packed_index) => DefinitionKind::Material { packed_index },
            w::DefinitionKind::Event => DefinitionKind::Event,
            w::DefinitionKind::Component(schema) => DefinitionKind::Component(schema.into()),
        };
        Self {
            id: d.id,
            name: d.name,
            kind,
        }
    }
}
