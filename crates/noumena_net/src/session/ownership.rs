//! Faction ownership and co-op permission tracking for pawns, structures, and zones.

use crate::handshake::{FactionId, FactionMode};
use std::collections::BTreeMap;

/// Tracks which faction owns each entity and enforces command authorization.
#[derive(Clone, Debug, Default)]
pub struct FactionOwnership {
    pub mode: FactionMode,
    owners: BTreeMap<u64, FactionId>,
}

impl FactionOwnership {
    #[must_use]
    pub fn new(mode: FactionMode) -> Self {
        Self {
            mode,
            owners: BTreeMap::new(),
        }
    }

    pub fn assign(&mut self, entity: u64, faction: FactionId) {
        let effective = match self.mode {
            FactionMode::SeparateColonies => faction,
            FactionMode::CoopShared => FactionId(1),
        };
        self.owners.insert(entity, effective);
    }

    #[must_use]
    pub fn owner_of(&self, entity: u64) -> Option<FactionId> {
        self.owners.get(&entity).copied()
    }

    /// Returns `Ok(())` if `caller` is allowed to command `entity`, or an error reason.
    pub fn authorize(&self, caller: FactionId, entity: u64) -> Result<(), String> {
        if self.mode == FactionMode::CoopShared {
            return Ok(());
        }
        match self.owners.get(&entity).copied() {
            Some(owner) if owner == caller => Ok(()),
            Some(owner) => Err(format!(
                "unauthorized: entity {entity} belongs to faction {}, caller is faction {}",
                owner.0, caller.0
            )),
            None => Ok(()),
        }
    }

    #[must_use]
    pub fn entities_of(&self, faction: FactionId) -> Vec<u64> {
        self.owners
            .iter()
            .filter_map(|(&e, &f)| (f == faction).then_some(e))
            .collect()
    }
}
