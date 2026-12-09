//! The base game's ecology rules, written against the public mod API only: the SDK's records,
//! profiles and `Host`, never the engine. Policy is a pure function of a species' profile
//! parameters, so a species of any package that names a base profile follows the same rules.
mod grass;
mod grazer;
mod location;
pub mod pawns;
pub mod profile;
pub use location::{chunk, wander};
mod rules;
pub use rules::BaseRules;
pub use rules::settlement;

#[cfg(target_arch = "wasm32")]
noumena_mod_sdk::export_rule!(BaseRules);
