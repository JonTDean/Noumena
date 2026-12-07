//! Complete package candidates built from a manifest and the files it declares.
mod load;
mod manifest;
mod order;
mod registry;

pub use load::{MAX_FILES, MAX_PACKAGE_BYTES, Package, PackageSet};
pub use manifest::{ApiVersion, Manifest};
pub use order::{Phase, System};
pub use registry::{
    Appearance, EcologyConfig, Material, ProceduralAppearance, Quad, Registry, SpriteAnimation,
    SpriteLayer, UiControlDef, UiExtensionDef, UiSurface,
};

use std::{error::Error, fmt, io, path::PathBuf};

#[derive(Debug)]
pub enum PackageError {
    Path(String),
    Limit(String),
    Io { path: PathBuf, source: io::Error },
    Manifest(String),
    Dependency(String),
    System(String),
    Data(String),
}

impl fmt::Display for PackageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(path) => write!(f, "invalid package path: {path}"),
            Self::Limit(reason) => write!(f, "package limit exceeded: {reason}"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Dependency(reason) | Self::System(reason) | Self::Data(reason) => {
                f.write_str(reason)
            }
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
