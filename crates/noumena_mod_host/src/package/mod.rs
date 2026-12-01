//! Complete package candidates built from a manifest and the files it declares.
mod load;
mod manifest;

pub use load::{Package, PackageSet};
pub use manifest::{ApiVersion, Manifest};

use std::{error::Error, fmt, io, path::PathBuf};

#[derive(Debug)]
pub enum PackageError {
    Path(String),
    Limit(String),
    Io { path: PathBuf, source: io::Error },
    Manifest(String),
}

impl fmt::Display for PackageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(path) => write!(f, "invalid package path: {path}"),
            Self::Limit(reason) => write!(f, "package limit exceeded: {reason}"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Manifest(reason) => write!(f, "invalid package manifest: {reason}"),
        }
    }
}

impl Error for PackageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
