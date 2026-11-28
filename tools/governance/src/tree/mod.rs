//! Walking governed roots and checking them against the structural limits.

mod check;
mod discover;
mod violation;

use std::fmt;
use std::path::PathBuf;

pub use check::check_roots;
pub use discover::discover_roots;
pub use violation::{Limits, Violation, ViolationKind};

#[derive(Debug)]
pub enum GovernanceError {
    MissingRoot(PathBuf),
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Metadata(String),
}

impl fmt::Display for GovernanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingRoot(p) => write!(f, "governed root is missing: {}", p.display()),
            Self::Io { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Metadata(msg) => write!(f, "cargo metadata failed: {msg}"),
        }
    }
}

impl std::error::Error for GovernanceError {}
