//! Bytes each import charges against the transfer budget for what crosses the canonical ABI:
//! its request records, then its results. Guest imports and native rules charge from these
//! same sizes, so both meet the budget identically.
use noumena_mod_sdk::{
    Batch, PathOutcome,
    guest::Event,
    schema::{Definition, DefinitionKind},
};

/// A `context` result.
pub const CONTEXT: usize = 16;
/// A `world-info` result.
pub const WORLD_INFO: usize = 80;
pub const WORLD_METADATA: usize = 16;
/// A definition key, besides a name's bytes.
pub const DEFINITION_KEY: usize = 12;
/// A component query.
pub const QUERY: usize = 72;
/// An event query.
pub const EVENT_QUERY: usize = 24;
/// One terrain position.
pub const COORD: usize = 12;
/// One terrain tile.
pub const TILE: usize = 4;
/// One spatial query.
pub const SPATIAL_QUERY: usize = 72;
/// One path request.
pub const PATH_REQUEST: usize = 56;
pub const NEIGHBOR_REQUEST: usize = 36;
pub const EDGE_MASK: usize = 4;
/// A random draw: stream and counter, then the value.
pub const RANDOM: usize = 24;
/// One spawned entity identity in a receipt.
pub const SPAWNED_ID: usize = 8;

pub fn batch(batch: &Batch) -> usize {
    batch.bytes.len() + 16
}

pub fn event(event: &Event) -> usize {
    event.payload.len() + 16
}

pub fn path(outcome: &PathOutcome) -> usize {
    match outcome {
        PathOutcome::Found(steps) => 8 + steps.len() * COORD,
        PathOutcome::Unreachable | PathOutcome::Budget => 4,
    }
}

pub fn definition(def: &Option<Definition>) -> usize {
    let Some(d) = def else { return 4 };
    let extra = match &d.kind {
        DefinitionKind::Component(_) => 12,
        DefinitionKind::Species(s) => {
            let parameters = s.profile.parameters.iter();
            32 + s.profile.name.len() + parameters.map(|(k, _)| k.len() + 16).sum::<usize>()
        }
        DefinitionKind::Appearance { asset } => 8 + asset.len(),
        DefinitionKind::Material { .. } | DefinitionKind::Event => 4,
    };
    16 + d.name.len() + extra
}
