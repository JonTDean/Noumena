mod defs;
mod queries;
pub mod sizes;

pub use defs::*;
pub use queries::*;

use noumena_mod_sdk::schema::{InputEvent, Instance};
use wasmtime::component::{ComponentType, Lower};

#[derive(Clone, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitInstance {
    pub entity: u64,
    pub species: u32,
    pub appearance: u32,
    pub position: WitCoord,
    pub state: Vec<u8>,
}

impl From<&Instance> for WitInstance {
    fn from(i: &Instance) -> Self {
        Self {
            entity: i.entity.get(),
            species: i.species.0,
            appearance: i.appearance,
            position: i.position.into(),
            state: i.state.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, ComponentType, Lower)]
#[component(record)]
pub struct WitInputEvent {
    pub kind: u32,
    pub value: i32,
    pub position: Option<WitCoord>,
}

impl From<&InputEvent> for WitInputEvent {
    fn from(e: &InputEvent) -> Self {
        Self {
            kind: e.kind,
            value: e.value,
            position: e.position.map(Into::into),
        }
    }
}
