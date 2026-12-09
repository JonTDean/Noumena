mod presentation;
pub use presentation::*;
mod ecology;
pub use ecology::*;
mod core;
pub use core::events::*;
pub use core::pawns::*;
pub use core::{events, pawns};
pub mod realm;
pub use realm::{factions, worlds};
pub mod settlement;

use crate::{ComponentId, SpeciesId};

/// Registry type and maximum bytes of one component value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaKind {
    Plant,
    Animal,
    Opaque,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schema {
    pub kind: SchemaKind,
    pub version: u32,
    pub max_bytes: u32,
}
/// Stable profile name with ordered named, integer policy parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub parameters: Vec<(String, i64)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeciesDefinition {
    pub species: SpeciesId,
    pub component: ComponentId,
    pub schema: Schema,
    pub profile: Profile,
    pub appearance: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefinitionKind {
    Component(Schema),
    Species(SpeciesDefinition),
    Appearance { asset: String },
    Material { packed_index: u16 },
    Event,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub id: u32,
    pub name: String,
    pub kind: DefinitionKind,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefinitionKey {
    Name(String),
    Id(u32),
}
