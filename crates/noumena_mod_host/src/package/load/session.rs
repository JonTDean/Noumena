use super::{PackageError, PackageSet, Registry, registry};
use crate::runtime::RuntimeState;
use noumena_mod_sdk::abi::MAX_STATE_BYTES;
use noumena_save::mods;
use semver::Version;
use std::collections::BTreeSet;
use xxhash_rust::xxh3::Xxh3;

impl PackageSet {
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

    /// Apply persisted world settings to a candidate's public definitions. Package bytes and
    /// content fingerprints remain immutable. The rule's initializer validates effective values.
    pub fn set_profile_parameters(
        &mut self,
        name: &str,
        values: &[(&str, i64)],
    ) -> Result<(), PackageError> {
        self.registry.profile_parameters(name, values)
    }

    pub fn snapshot_packages(&self, state: &RuntimeState) -> Vec<mods::Package> {
        self.packages()
            .map(|pkg| {
                let m = pkg.manifest();
                mods::Package {
                    id: m.id.clone(),
                    version: m.version.to_string(),
                    content: pkg.fingerprint(),
                    state_schema: m.state_schema,
                    state: state.package(&m.id).map(<[u8]>::to_vec),
                }
            })
            .collect()
    }

    /// Admit exact identities, or a new version and schema that must migrate before publication.
    pub fn admit_saved_packages(
        &self,
        saved: &[mods::Package],
    ) -> Result<BTreeSet<String>, String> {
        let mut migrate = BTreeSet::new();
        let mut previous = None;
        for old in saved {
            if previous >= Some(&old.id)
                || old.state_schema == 0
                || old
                    .state
                    .as_ref()
                    .is_some_and(|s| s.len() > MAX_STATE_BYTES)
            {
                return Err(format!(
                    "invalid saved package order, schema or state size for {}",
                    old.id
                ));
            }
            previous = Some(&old.id);
            let p = self.package(&old.id).ok_or_else(|| {
                format!("missing saved package {} version {}", old.id, old.version)
            })?;
            let m = p.manifest();
            let v = Version::parse(&old.version)
                .map_err(|e| format!("saved version of {}: {e}", old.id))?;
            if m.version == v
                && p.fingerprint() == old.content
                && m.state_schema == old.state_schema
            {
                continue;
            }
            if p.fingerprint() != old.content
                && m.version.cmp_precedence(&v).is_gt()
                && m.state_schema > old.state_schema
                && old.state.is_some()
            {
                migrate.insert(old.id.clone());
                continue;
            }
            return Err(format!(
                "incompatible package {}: expected {} / {:032x} / schema {}, found {} / {:032x} / schema {}",
                old.id,
                old.version,
                old.content,
                old.state_schema,
                m.version,
                p.fingerprint(),
                m.state_schema
            ));
        }
        Ok(migrate)
    }

    /// Restore the saved name table. Every root from an unchanged package must already
    /// have an ID, even when appending it would coincidentally produce the previous ID.
    pub fn restore_saved_registry(
        &mut self,
        saved: &[mods::Package],
        names: &[String],
    ) -> Result<(), String> {
        let migrating = self.admit_saved_packages(saved)?;
        let owners: BTreeSet<_> = saved.iter().map(|p| p.id.as_str()).collect();
        let present: BTreeSet<_> = names.iter().map(String::as_str).collect();
        for name in &present {
            if !name
                .split_once(':')
                .is_some_and(|(owner, _)| owners.contains(owner))
            {
                return Err(format!("saved definition {name} has no saved package"));
            }
        }
        for name in self.registry().names() {
            let (owner, _) = name.split_once(':').expect("validated stable name");
            if owners.contains(owner) && !migrating.contains(owner) && !present.contains(name) {
                return Err(format!("missing saved definition ID for {name}"));
            }
        }
        self.restore_names(names).map_err(|e| e.to_string())
    }

    /// Package-only identity for native presentation, independent of saved definition ID order.
    pub fn content_identity(&self) -> u128 {
        let mut hash = Xxh3::new();
        hash.update(b"noumena:content:1\0");
        for package in self.packages() {
            hash.update(&package.fingerprint().to_le_bytes());
        }
        hash.digest128()
    }

    /// Hash fixed package fingerprints and ID-ordered, length-framed stable names once per world.
    pub fn identity(&self) -> u128 {
        let mut hash = Xxh3::new();
        hash.update(b"noumena:registry:1\0");
        hash.update(&(self.packages.len() as u64).to_le_bytes());
        for pkg in self.packages() {
            hash.update(&pkg.fingerprint().to_le_bytes());
        }
        for name in self.registry.names() {
            hash.update(&(name.len() as u64).to_le_bytes());
            hash.update(name.as_bytes());
        }
        hash.digest128()
    }
}
