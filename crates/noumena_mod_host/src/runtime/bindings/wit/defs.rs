use noumena_mod_sdk::{
    FaultCode, HostError,
    schema::{Definition, DefinitionKind, Profile, Schema, SchemaKind, SpeciesDefinition},
};
use wasmtime::component::{ComponentType, Lift, Lower, WasmStr};

#[repr(u8)]
#[derive(Clone, Copy, Debug, ComponentType, Lower)]
#[component(enum)]
pub enum WitFaultCode {
    #[component(name = "malformed")]
    Malformed,
    #[component(name = "invalid-id")]
    InvalidId,
    #[component(name = "limit")]
    Limit,
    #[component(name = "unavailable")]
    Unavailable,
    #[component(name = "read-only")]
    ReadOnly,
    #[component(name = "invalid-transition")]
    InvalidTransition,
    #[component(name = "footprint")]
    Footprint,
    #[component(name = "protocol")]
    Protocol,
    #[component(name = "trap")]
    Trap,
    #[component(name = "fuel")]
    Fuel,
    #[component(name = "memory")]
    Memory,
    #[component(name = "watchdog")]
    Watchdog,
    #[component(name = "incompatible")]
    Incompatible,
}

impl From<FaultCode> for WitFaultCode {
    fn from(code: FaultCode) -> Self {
        match code {
            FaultCode::Malformed => Self::Malformed,
            FaultCode::InvalidId => Self::InvalidId,
            FaultCode::Limit => Self::Limit,
            FaultCode::Unavailable => Self::Unavailable,
            FaultCode::ReadOnly => Self::ReadOnly,
            FaultCode::InvalidTransition => Self::InvalidTransition,
            FaultCode::Footprint => Self::Footprint,
            FaultCode::Protocol => Self::Protocol,
            FaultCode::Trap => Self::Trap,
            FaultCode::Fuel => Self::Fuel,
            FaultCode::Memory => Self::Memory,
            FaultCode::Watchdog => Self::Watchdog,
            FaultCode::Incompatible => Self::Incompatible,
        }
    }
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitHostError {
    pub code: WitFaultCode,
    pub message: String,
}

impl From<HostError> for WitHostError {
    fn from(err: HostError) -> Self {
        Self {
            code: err.code.into(),
            message: err.message,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, ComponentType, Lower)]
#[component(enum)]
pub enum WitSchemaKind {
    #[component(name = "plant")]
    Plant,
    #[component(name = "animal")]
    Animal,
    #[component(name = "opaque")]
    Opaque,
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitSchema {
    pub kind: WitSchemaKind,
    pub version: u32,
    #[component(name = "max-bytes")]
    pub max_bytes: u32,
}

impl From<Schema> for WitSchema {
    fn from(s: Schema) -> Self {
        let kind = match s.kind {
            SchemaKind::Plant => WitSchemaKind::Plant,
            SchemaKind::Animal => WitSchemaKind::Animal,
            SchemaKind::Opaque => WitSchemaKind::Opaque,
        };
        Self {
            kind,
            version: s.version,
            max_bytes: s.max_bytes,
        }
    }
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitProfile {
    pub name: String,
    pub parameters: Vec<(String, i64)>,
}

impl From<Profile> for WitProfile {
    fn from(p: Profile) -> Self {
        Self {
            name: p.name,
            parameters: p.parameters,
        }
    }
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitSpeciesDefinition {
    pub species: u32,
    pub component: u32,
    pub schema: WitSchema,
    pub profile: WitProfile,
    pub appearance: u32,
}

impl From<SpeciesDefinition> for WitSpeciesDefinition {
    fn from(s: SpeciesDefinition) -> Self {
        Self {
            species: s.species.0,
            component: s.component.0,
            schema: s.schema.into(),
            profile: s.profile.into(),
            appearance: s.appearance,
        }
    }
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(variant)]
pub enum WitDefinitionKind {
    #[component(name = "component")]
    Component(WitSchema),
    #[component(name = "species")]
    Species(WitSpeciesDefinition),
    #[component(name = "appearance")]
    Appearance(String),
    #[component(name = "material")]
    Material(u16),
    #[component(name = "event")]
    Event,
}

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitDefinition {
    pub id: u32,
    pub name: String,
    pub kind: WitDefinitionKind,
}

impl From<Definition> for WitDefinition {
    fn from(d: Definition) -> Self {
        let kind = match d.kind {
            DefinitionKind::Component(s) => WitDefinitionKind::Component(s.into()),
            DefinitionKind::Species(s) => WitDefinitionKind::Species(s.into()),
            DefinitionKind::Appearance { asset } => WitDefinitionKind::Appearance(asset),
            DefinitionKind::Material { packed_index } => WitDefinitionKind::Material(packed_index),
            DefinitionKind::Event => WitDefinitionKind::Event,
        };
        Self {
            id: d.id,
            name: d.name,
            kind,
        }
    }
}

#[derive(ComponentType, Lift)]
#[component(variant)]
pub enum WitDefinitionKey {
    #[component(name = "name")]
    Name(WasmStr),
    #[component(name = "id")]
    Id(u32),
}

pub fn definition_wire_bytes(def: &Option<Definition>) -> usize {
    let Some(d) = def else { return 4 };
    let extra = match &d.kind {
        DefinitionKind::Component(_) => 12,
        DefinitionKind::Species(s) => {
            32 + s.profile.name.len()
                + s.profile
                    .parameters
                    .iter()
                    .map(|(k, _)| k.len() + 16)
                    .sum::<usize>()
        }
        DefinitionKind::Appearance { asset } => 8 + asset.len(),
        DefinitionKind::Material { .. } | DefinitionKind::Event => 4,
    };
    16 + d.name.len() + extra
}
