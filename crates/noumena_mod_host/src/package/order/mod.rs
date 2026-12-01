mod systems;

pub(super) use systems::SystemOrder;
pub use systems::{Phase, System};

use super::{Package, PackageError};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn packages(packages: &BTreeMap<String, Package>) -> Result<Vec<String>, PackageError> {
    let mut graph = BTreeMap::new();
    for (id, package) in packages {
        let mut deps = BTreeSet::new();
        for (dependency, version) in &package.manifest().dependencies {
            let available = packages.get(dependency).map(|p| &p.manifest().version);
            if !available.is_some_and(|actual| version.matches(actual)) {
                return Err(PackageError::Dependency(format!(
                    "{id} requires {dependency} {version}, found {available:?}"
                )));
            }
            deps.insert(dependency.clone());
        }
        graph.insert(id.clone(), deps);
    }
    sorted(graph)
        .map_err(|id| PackageError::Dependency(format!("package dependency cycle at {id}")))
}

/// Select the least ready key at each step. Graph sizes are bounded at admission.
fn sorted<K: Ord + Clone>(mut edges: BTreeMap<K, BTreeSet<K>>) -> Result<Vec<K>, K> {
    let mut order = Vec::with_capacity(edges.len());
    while let Some((first, _)) = edges.first_key_value() {
        let ready = edges.iter().find(|(_, deps)| deps.is_empty());
        let Some((next, _)) = ready else {
            return Err(first.clone());
        };
        let next = next.clone();
        edges.remove(&next);
        for deps in edges.values_mut() {
            deps.remove(&next);
        }
        order.push(next);
    }
    Ok(order)
}
