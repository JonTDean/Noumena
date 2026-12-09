//! Utility power networks, battery storage, brownout curtailment, and machine maintenance (`T20`, `T21`).

use noumena_mod_sdk::{
    EntityId,
    schema::settlement::{
        RuleError,
        economy::{PowerAllocation, PowerKind, PowerNodeRecord, allocate_power},
    },
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PowerNodeData {
    pub entity: u64,
    pub network_id: u64,
    pub kind: u8,
    pub capacity: u64,
    pub stored: u64,
    pub max_storage: u64,
    pub priority: u8,
    pub condition: u16,
    pub fueled: bool,
    pub powered_last_tick: bool,
}

impl PowerNodeData {
    fn to_sdk(&self) -> PowerNodeRecord {
        let kind = match self.kind {
            0 => PowerKind::Generator,
            2 => PowerKind::Battery,
            _ => PowerKind::Consumer,
        };
        PowerNodeRecord {
            entity: EntityId::new(self.entity).expect("non-zero entity id"),
            network_id: self.network_id,
            kind,
            capacity: self.capacity,
            stored: self.stored,
            max_storage: self.max_storage,
            priority: self.priority,
            condition: self.condition,
            fueled: self.fueled,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PowerGridState {
    pub nodes: BTreeMap<u64, PowerNodeData>,
    pub last_generated: u64,
    pub last_discharged: u64,
    pub last_charged: u64,
    pub last_curtailed: u32,
}

impl PowerGridState {
    pub fn add_node(&mut self, node: PowerNodeData) {
        self.nodes.insert(node.entity, node);
    }

    /// Removing a node immediately invalidates its network and pauses dependent consumers (`S07`).
    pub fn remove_node(&mut self, entity: u64) -> bool {
        let Some(removed) = self.nodes.remove(&entity) else {
            return false;
        };
        if removed.kind == 0 {
            for n in self.nodes.values_mut() {
                if n.network_id == removed.network_id && n.kind == 1 {
                    n.powered_last_tick = false;
                }
            }
        }
        true
    }

    pub fn set_priority(&mut self, entity: u64, priority: u8) -> Result<(), RuleError> {
        let n = self.nodes.get_mut(&entity).ok_or(RuleError::NotFound)?;
        n.priority = priority;
        Ok(())
    }

    /// Steps every power network with strict per-step energy conservation (`contracts.md` §7).
    pub fn step_networks(&mut self) -> Result<PowerAllocation, RuleError> {
        let mut by_net: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for (&id, n) in &self.nodes {
            by_net.entry(n.network_id).or_default().push(id);
        }
        let mut totals = PowerAllocation::default();
        for ids in by_net.values() {
            let mut sdk_nodes: Vec<PowerNodeRecord> =
                ids.iter().map(|id| self.nodes[id].to_sdk()).collect();
            let alloc = allocate_power(&mut sdk_nodes)?;
            for sdk in &sdk_nodes {
                if let Some(n) = self.nodes.get_mut(&sdk.entity.get()) {
                    n.stored = sdk.stored;
                    if n.kind == 1 {
                        n.powered_last_tick =
                            alloc.consumer_allocs.iter().any(|(e, _)| *e == sdk.entity);
                    }
                }
            }
            totals.generated += alloc.generated;
            totals.battery_discharged += alloc.battery_discharged;
            totals.battery_charged += alloc.battery_charged;
            totals.consumer_allocs.extend(alloc.consumer_allocs);
            totals.curtailed.extend(alloc.curtailed);
        }
        self.last_generated = totals.generated;
        self.last_discharged = totals.battery_discharged;
        self.last_charged = totals.battery_charged;
        self.last_curtailed = totals.curtailed.len() as u32;
        Ok(totals)
    }

    #[must_use]
    pub fn is_powered(&self, entity: u64) -> bool {
        self.nodes
            .get(&entity)
            .is_some_and(|n| n.condition > 0 && n.powered_last_tick)
    }

    /// Applies wear to running machinery; repairs restore condition when parts + labor are spent.
    pub fn apply_wear(&mut self, entity: u64, wear: u16) {
        if let Some(n) = self.nodes.get_mut(&entity) {
            n.condition = n.condition.saturating_sub(wear);
            if n.condition == 0 {
                n.powered_last_tick = false;
            }
        }
    }

    pub fn repair_node(&mut self, entity: u64, amount: u16) -> Result<(), RuleError> {
        let n = self.nodes.get_mut(&entity).ok_or(RuleError::NotFound)?;
        n.condition = n.condition.saturating_add(amount).min(1000);
        Ok(())
    }
}
