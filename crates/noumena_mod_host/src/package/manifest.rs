use super::{PackageError, System};
use semver::{Version, VersionReq};
use serde::Deserialize;
use std::collections::BTreeMap;

pub(super) const MANIFEST: &str = "package.toml";
pub(super) const MAX_DATA_BYTES: usize = 1 << 20;
pub(super) const MAX_COMPONENT_BYTES: usize = 16 << 20;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ApiVersion {
    pub major: u32,
    pub minor: u32,
}

impl ApiVersion {
    /// Frozen release-candidate label for the v0.10 Mod API.
    pub const RC_LABEL: &'static str = "1.0.0-rc.1";

    /// Major and minor from the public `noumena:api@1.0.0-rc.1` WIT package.
    pub const SUPPORTED: Self = Self { major: 1, minor: 0 };

    /// Accepts `1.0` (frozen `1.0.0-rc.1` target) and `0.1..=0.7` transition packages.
    #[must_use]
    pub const fn is_supported(self) -> bool {
        (self.major == 1 && self.minor == 0)
            || (self.major == 0 && self.minor >= 1 && self.minor <= 7)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub version: Version,
    /// Version of the opaque package state and owned component migration contract.
    #[serde(default = "initial_schema")]
    pub state_schema: u32,
    pub api: ApiVersion,
    pub name: Option<String>,
    pub license: Option<String>,
    #[serde(default)]
    pub data: Vec<String>,
    #[serde(default)]
    pub assets: Vec<String>,
    pub server: Option<String>,
    pub client: Option<String>,
    #[serde(default)]
    pub dependencies: BTreeMap<String, VersionReq>,
    #[serde(default)]
    pub systems: Vec<System>,
}

const fn initial_schema() -> u32 {
    1
}

impl Manifest {
    /// Parse manifest metadata and enforce identity, SemVer and the public API version.
    pub fn parse(bytes: &[u8]) -> Result<Self, PackageError> {
        let manifest: Self =
            toml::from_slice(bytes).map_err(|e| PackageError::Manifest(e.to_string()))?;
        if manifest.state_schema == 0 {
            return Err(PackageError::Manifest(
                "state_schema must be positive".into(),
            ));
        }
        if !package_id(&manifest.id) {
            return Err(PackageError::Manifest(format!(
                "invalid package ID {}",
                manifest.id
            )));
        }
        if !manifest.api.is_supported() {
            return Err(PackageError::Manifest(format!(
                "unsupported API for {}",
                manifest.id
            )));
        }
        Ok(manifest)
    }

    pub(super) fn files(&self) -> impl Iterator<Item = (&str, usize)> {
        let data = self.data.iter().map(|p| (p.as_str(), MAX_DATA_BYTES));
        let assets = self.assets.iter().map(|p| (p.as_str(), usize::MAX));
        let components = self
            .server
            .iter()
            .chain(self.client.iter())
            .map(|p| (p.as_str(), MAX_COMPONENT_BYTES));
        data.chain(assets).chain(components)
    }
}

fn package_id(id: &str) -> bool {
    id.contains('.') && id.split('.').all(identifier)
}

pub(super) fn identifier(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub(super) fn stable_name(value: &str) -> Option<(&str, &str)> {
    let (package, local) = value.split_once(':')?;
    (package_id(package) && identifier(local)).then_some((package, local))
}
