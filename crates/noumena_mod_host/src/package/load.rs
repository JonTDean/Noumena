use super::manifest::{MANIFEST, MAX_DATA_BYTES};
use xxhash_rust::xxh3::Xxh3;
mod path;
mod platform;
mod reload;
mod session;

use super::order::{self, SystemOrder};

use super::{Manifest, PackageError, Registry, registry};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const MAX_PACKAGES: usize = 64;
pub const MAX_FILES: usize = 256;
pub const MAX_PACKAGE_BYTES: usize = 64 << 20;

/// The exact validated bytes of a package, indexed by canonical manifest path.
#[derive(Clone, Debug)]
pub struct Package {
    manifest: Manifest,
    files: std::sync::Arc<BTreeMap<String, Vec<u8>>>,
    fingerprint: u128,
}

impl Package {
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn file(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }

    pub fn files(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.files
            .iter()
            .map(|(key, bytes)| (key.as_str(), bytes.as_slice()))
    }

    /// XXH3-128 over versioned framing, sorted relative paths and exact file bytes.
    pub fn fingerprint(&self) -> u128 {
        self.fingerprint
    }

    pub fn load(root: &Path) -> Result<Self, PackageError> {
        let root = path::PackageRoot::open(root)?;
        Self::from_reader(|relative, limit| root.read(relative, limit))
    }

    /// Admit an exact in-memory file set under the directory reader's manifest and size rules.
    pub fn from_embedded(files: &[(&str, &[u8])]) -> Result<Self, PackageError> {
        if files.len() > MAX_FILES {
            return Err(PackageError::Limit("embedded file count".into()));
        }
        let mut contents = BTreeMap::new();
        for &(name, bytes) in files {
            path::relative_path(name)?;
            if contents.insert(name, bytes).is_some() {
                return Err(PackageError::Manifest(format!(
                    "duplicate embedded file {name}"
                )));
            }
        }
        let package = Package::from_reader(|name, limit| {
            let bytes = contents
                .get(name)
                .ok_or_else(|| PackageError::Path(name.to_owned()))?;
            if bytes.len() > limit {
                return Err(PackageError::Limit(format!("bytes in {name}")));
            }
            Ok(bytes.to_vec())
        })?;
        if package.files.len() != contents.len() {
            return Err(PackageError::Manifest("undeclared embedded file".into()));
        }
        Ok(package)
    }

    fn from_reader(
        mut read: impl FnMut(&str, usize) -> Result<Vec<u8>, PackageError>,
    ) -> Result<Self, PackageError> {
        let bytes = read(MANIFEST, MAX_DATA_BYTES)?;
        let mut remaining = MAX_PACKAGE_BYTES - bytes.len();
        let manifest = Manifest::parse(&bytes)?;
        let mut files = BTreeMap::from([(MANIFEST.to_owned(), bytes)]);
        for (relative, limit) in manifest.files() {
            if files.contains_key(relative) {
                return Err(PackageError::Manifest(format!(
                    "file declared twice: {relative}"
                )));
            }
            if files.len() == MAX_FILES {
                return Err(PackageError::Limit(format!("files in {}", manifest.id)));
            }
            path::relative_path(relative)?;
            let bytes = read(relative, limit.min(remaining))?;
            remaining -= bytes.len();
            files.insert(relative.to_owned(), bytes);
        }
        let mut hash = Xxh3::new();
        hash.update(b"noumena:package:1\0");
        for (path, bytes) in &files {
            for part in [path.as_bytes(), bytes] {
                hash.update(&(part.len() as u64).to_le_bytes());
                hash.update(part);
            }
        }
        Ok(Self {
            manifest,
            files: files.into(),
            fingerprint: hash.digest128(),
        })
    }
}

/// An immutable package set sorted by stable package ID.
#[derive(Clone, Debug)]
pub struct PackageSet {
    packages: BTreeMap<String, Package>,
    package_order: Vec<String>,
    systems: SystemOrder,
    registry: Registry,
}

impl PackageSet {
    /// Load a candidate from package roots. An error leaves any existing set untouched.
    pub fn load(paths: &[PathBuf]) -> Result<Self, PackageError> {
        Self::from_packages(paths, None)
    }

    /// Loads an embedded package beside filesystem packages using the same file, manifest,
    /// registry, ordering and fingerprint rules. The supplied slices are borrowed until validated.
    pub fn with_embedded(files: &[(&str, &[u8])], paths: &[PathBuf]) -> Result<Self, PackageError> {
        if files.len() > MAX_FILES || paths.len() >= MAX_PACKAGES {
            return Err(PackageError::Limit("embedded file or package count".into()));
        }
        Self::from_packages(paths, Some(Package::from_embedded(files)?))
    }

    fn from_packages(paths: &[PathBuf], embedded: Option<Package>) -> Result<Self, PackageError> {
        if paths.len() > MAX_PACKAGES {
            return Err(PackageError::Limit("package count".into()));
        }
        let candidates = embedded
            .into_iter()
            .map(Ok)
            .chain(paths.iter().map(|p| Package::load(p)));
        Self::assemble(candidates)
    }

    /// Add one already admitted archive or directory to a candidate, resolving its references
    /// against all selected dependencies using the same registry and schedule as directory loads.
    pub fn with_package(self, package: Package) -> Result<Self, PackageError> {
        if self.packages.len() >= MAX_PACKAGES {
            return Err(PackageError::Limit("package count".into()));
        }
        Self::assemble(self.packages.into_values().chain([package]).map(Ok))
    }

    fn assemble(
        candidates: impl Iterator<Item = Result<Package, PackageError>>,
    ) -> Result<Self, PackageError> {
        let mut packages = BTreeMap::new();
        let mut records = BTreeMap::new();
        for package in candidates {
            let package = package?;
            let id = package.manifest().id.clone();
            records.insert(id.clone(), registry::parse(&package)?);
            if packages.insert(id.clone(), package).is_some() {
                return Err(PackageError::Manifest(format!("duplicate package ID {id}")));
            }
        }
        let package_order = order::packages(&packages)?;
        let systems = SystemOrder::build(&packages)?;
        let registry = Registry::build(&packages, records, &[])?;
        Ok(Self {
            packages,
            package_order,
            systems,
            registry,
        })
    }

    /// Bind saved names to their original IDs before resolving species and appearance references.
    /// Additional names take the next available IDs in stable name order.
    pub fn restore_names(&mut self, names: &[String]) -> Result<(), PackageError> {
        let records = self
            .packages
            .iter()
            .map(|(id, pkg)| Ok((id.clone(), registry::parse(pkg)?)))
            .collect::<Result<_, PackageError>>()?;
        self.registry = Registry::build(&self.packages, records, names)?;
        Ok(())
    }

    /// Dependency-first order with ties broken by package ID.
    pub fn package_order(&self) -> &[String] {
        &self.package_order
    }

    /// Active system IDs in phase and dependency order.
    pub fn systems(&self) -> &[String] {
        &self.systems.ids
    }

    /// The final active system replacing a declared ID, if any.
    pub fn replacement(&self, id: &str) -> Option<&str> {
        self.systems.replacements.get(id).map(String::as_str)
    }

    pub fn system(&self, id: &str) -> Option<&super::System> {
        let (owner, _) = id.split_once(':')?;
        self.package(owner)?
            .manifest()
            .systems
            .iter()
            .find(|system| system.id == id)
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    pub fn appearance_asset(&self, id: u32) -> Option<&[u8]> {
        let (owner, path) = self.registry.appearance(id)?;
        self.package(owner)?.file(path)
    }

    pub fn packages(&self) -> impl Iterator<Item = &Package> {
        self.packages.values()
    }

    pub fn package(&self, id: &str) -> Option<&Package> {
        self.packages.get(id)
    }
}
