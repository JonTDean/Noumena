//! Restore into a disposable runtime with an unopened plan clock. Only new packages initialize.
mod reload;
use super::{
    PackageRule, Runtime, RuntimeState, SystemStatus, native,
    rules::{invoke, occupied},
};
use crate::{
    package::PackageSet,
    runtime::{HostSlot, InvocationHost, InvocationMeta, fault_from_status},
};
use noumena_save::mods;
use std::collections::{BTreeMap, BTreeSet};

type SavedSystem = (String, Option<(u32, u64)>);

impl RuntimeState {
    pub fn snapshot_systems(&self) -> Vec<SavedSystem> {
        self.systems()
            .map(|(id, status)| {
                (
                    id.to_owned(),
                    match status {
                        SystemStatus::Enabled => None,
                        SystemStatus::Disabled { code, tick } => Some((code as u32, tick)),
                    },
                )
            })
            .collect()
    }

    fn restore_systems(
        &mut self,
        saved: &[SavedSystem],
        tick: u64,
        exact: &BTreeSet<&str>,
    ) -> Result<(), String> {
        let mut previous = None;
        let mut seen = BTreeSet::new();
        for (id, fault) in saved {
            if previous >= Some(id) {
                return Err(format!("unordered or duplicate saved system {id}"));
            }
            previous = Some(id);
            let status = self
                .systems
                .get_mut(id)
                .ok_or_else(|| format!("missing saved system {id}; start a fresh world with this replacement configuration"))?;
            seen.insert(id);
            *status = match fault {
                None => SystemStatus::Enabled,
                Some((number, at)) => {
                    let code = fault_from_status(*number)
                        .filter(|code| *code as u32 == *number && *at <= tick)
                        .ok_or_else(|| format!("invalid saved fault for {id}"))?;
                    SystemStatus::Disabled { code, tick: *at }
                }
            };
        }
        for id in self.systems.keys() {
            let (owner, _) = id.split_once(':').ok_or("invalid system namespace")?;
            if exact.contains(owner) && !seen.contains(id) {
                return Err(format!("missing saved status for {id}"));
            }
        }
        Ok(())
    }
}

impl<H: InvocationHost + 'static> Runtime<H> {
    /// Restore all package bytes/statuses and migrate changed owners, in dependency order.
    /// `derived` identifies a package whose catalog derives entirely from effective definitions:
    /// its migration hook also runs on unchanged bytes and must reproduce them on exact restore.
    pub fn restore_candidate(
        &mut self,
        slot: &mut HostSlot<H>,
        set: &PackageSet,
        packages: &[mods::Package],
        systems: &[SavedSystem],
        tick: u64,
        derived: Option<&str>,
    ) -> Result<(), String> {
        occupied(slot).map_err(|e| e.to_string())?;
        let migrations = set.admit_saved_packages(packages)?;
        let changed = !migrations.is_empty() || packages.len() != set.packages().count();
        let mut saved = BTreeMap::new();
        let mut exact = BTreeSet::new();
        for old in packages {
            if old.state.is_some() != self.state.packages.contains_key(&old.id) {
                return Err(format!("saved rule/state presence differs for {}", old.id));
            }
            if !migrations.contains(&old.id) {
                exact.insert(old.id.as_str());
            }
            saved.insert(old.id.as_str(), old);
        }
        self.state.restore_systems(systems, tick, &exact)?;
        for (package, rule) in &self.packages {
            let old = saved.get(package.as_str()).copied();
            let before = old.and_then(|p| p.state.as_deref());
            let migrate = migrations.contains(package) || derived == Some(package);
            let system = if before.is_some() {
                "migrate-state"
            } else {
                "initialize"
            };
            let meta = InvocationMeta {
                package,
                system,
                tick,
            };
            let bytes = match (before, old) {
                (Some(state), Some(old)) if migrate => {
                    let from = old.state_schema;
                    let to = set
                        .package(package)
                        .expect("admitted package")
                        .manifest()
                        .state_schema;
                    // An unchanged derived catalog can republish bytes after reading effective
                    // definitions. Only an actual versioned migration can commit owned deltas.
                    let commit = migrations.contains(package);
                    let next = invoke(slot, meta, commit, |slot| match rule {
                        PackageRule::Native(rule) => {
                            native::migrate(slot, meta, &**rule, from, to, state)
                        }
                        PackageRule::Guest(rule) => {
                            rule.invoke_migrate(slot, package, tick, from, to, state)
                        }
                    })
                    .map_err(|e| e.to_string())?;
                    if !changed && next != state {
                        return Err(format!("saved derived state differs for {package}"));
                    }
                    next
                }
                (Some(state), _) => state.to_vec(),
                _ => invoke(slot, meta, true, |slot| rule.initialize(slot, meta))
                    .map_err(|e| e.to_string())?,
            };
            self.state.packages.insert(package.clone(), bytes);
        }
        Ok(())
    }
}
