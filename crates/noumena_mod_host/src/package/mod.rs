mod manifest;

pub use manifest::{ApiVersion, Manifest};

#[derive(Debug)]
pub enum PackageError {
    Manifest(String),
}

impl std::fmt::Display for PackageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Manifest(reason) => write!(f, "invalid package manifest: {reason}"),
        }
    }
}
impl std::error::Error for PackageError {}
