use super::sorted;
use crate::package::{Package, PackageError, manifest::stable_name};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const MAX_SYSTEMS: usize = 128;

/// Stages in simulation tick order.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Plants,
    Animals,
    Pawns,
    Settlement,
    Events,
    Worlds,
    Factions,
    Liquids,
    Lifecycle,
}

impl Phase {
    /// Every phase, in tick order.
    pub const ALL: [Phase; 9] = [
        Phase::Plants,
        Phase::Animals,
        Phase::Pawns,
        Phase::Settlement,
        Phase::Events,
        Phase::Worlds,
        Phase::Factions,
        Phase::Liquids,
        Phase::Lifecycle,
    ];
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct System {
    pub id: String,
    pub phase: Phase,
    #[serde(default)]
    pub before: Vec<String>,
    #[serde(default)]
    pub after: Vec<String>,
    #[serde(default)]
    pub replaces: Vec<String>,
}

type Key<'a> = (Phase, &'a str, &'a str);
#[derive(Clone, Debug)]
pub(in crate::package) struct SystemOrder {
    pub ids: Vec<String>,
    pub replacements: BTreeMap<String, String>,
}

impl SystemOrder {
    pub fn build(packages: &BTreeMap<String, Package>) -> Result<Self, PackageError> {
        let count: usize = packages.values().map(|p| p.manifest().systems.len()).sum();
        if count > MAX_SYSTEMS {
            return Err(PackageError::Limit("session systems".into()));
        }
        let mut systems = BTreeMap::new();
        for (owner, package) in packages {
            for system in &package.manifest().systems {
                if !stable_name(&system.id).is_some_and(|(namespace, _)| namespace == owner) {
                    return Err(invalid(&system.id, "outside package namespace"));
                }
                let key = (system.phase, owner.as_str(), system.id.as_str());
                if systems.insert(system.id.as_str(), (key, system)).is_some() {
                    return Err(invalid(&system.id, "duplicate ID"));
                }
            }
        }
        let mut replacement = BTreeMap::new();
        for &(key, system) in systems.values() {
            for target in &system.replaces {
                let &(original, _) = systems.get(target.as_str()).ok_or_else(|| {
                    invalid(&system.id, &format!("unknown replacement target {target}"))
                })?;
                if !packages[key.1]
                    .manifest()
                    .dependencies
                    .contains_key(original.1)
                {
                    return Err(invalid(
                        &system.id,
                        &format!("replacement requires dependency on {}", original.1),
                    ));
                }
                if key.0 != original.0 {
                    return Err(invalid(
                        &system.id,
                        &format!("replacement must use the phase of {target}"),
                    ));
                }
                if replacement.insert(original, key).is_some() {
                    return Err(invalid(target, "multiple replacements"));
                }
            }
        }
        let active = |mut key| {
            // Every replacement edge points from a dependency toward its dependent.
            while let Some(&next) = replacement.get(&key) {
                key = next;
            }
            key
        };
        let mut graph: BTreeMap<_, _> = systems
            .values()
            .map(|(key, _)| (active(*key), BTreeSet::new()))
            .collect();
        for &(key, system) in systems.values() {
            for target in &system.before {
                let other = target_key(system, target, &systems)?;
                add_edge(&mut graph, (key, active(key)), (other, active(other)))?;
            }
            for target in &system.after {
                let other = target_key(system, target, &systems)?;
                add_edge(&mut graph, (other, active(other)), (key, active(key)))?;
            }
        }
        let order = sorted(graph).map_err(|key| invalid(key.2, "ordering cycle"))?;
        Ok(Self {
            ids: order.into_iter().map(|key| key.2.to_owned()).collect(),
            replacements: replacement
                .keys()
                .map(|key| (key.2.to_owned(), active(*key).2.to_owned()))
                .collect(),
        })
    }
}

fn target_key<'a>(
    system: &System,
    target: &str,
    systems: &BTreeMap<&str, (Key<'a>, &System)>,
) -> Result<Key<'a>, PackageError> {
    systems
        .get(target)
        .map(|(key, _)| *key)
        .ok_or_else(|| invalid(&system.id, &format!("unknown ordering target {target}")))
}

fn add_edge<'a>(
    graph: &mut BTreeMap<Key<'a>, BTreeSet<Key<'a>>>,
    (raw_before, before): (Key<'a>, Key<'a>),
    (raw_after, after): (Key<'a>, Key<'a>),
) -> Result<(), PackageError> {
    if before.0 > after.0 {
        return Err(invalid(
            after.2,
            &format!("phase conflicts with {}", before.2),
        ));
    }
    if before == after && raw_before != raw_after && raw_before != before && raw_after != after {
        return Ok(());
    }
    graph.get_mut(&after).expect("active system").insert(before);
    Ok(())
}

fn invalid(id: &str, reason: &str) -> PackageError {
    PackageError::System(format!("system {id}: {reason}"))
}

#[cfg(test)]
mod tests {
    use super::Phase;

    #[test]
    fn every_phase_has_its_place_in_tick_order() {
        // Adding a phase breaks this match until the phase has its place in `Phase::ALL`.
        let place = |phase| match phase {
            Phase::Plants => 0,
            Phase::Animals => 1,
            Phase::Pawns => 2,
            Phase::Settlement => 3,
            Phase::Events => 4,
            Phase::Worlds => 5,
            Phase::Factions => 6,
            Phase::Liquids => 7,
            Phase::Lifecycle => 8,
        };
        let places: Vec<usize> = Phase::ALL.into_iter().map(place).collect();
        assert_eq!(places, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(Phase::ALL.is_sorted(), "`Ord` follows the tick");
    }
}
