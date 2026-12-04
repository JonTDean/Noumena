//! Noumena's release tooling: the release gate that ties tags to the roadmap's version
//! docs, and the one-command release preparation (`noumena-release prepare`).

pub mod gate;
pub mod prepare;

pub use prepare::tag;
