//! v0.5 Living Settlements Economy schemas: physical goods, containers, recipes, power grids.

pub mod transit;

pub use transit::{
    BlockLease, BlockRequest, Journey, JourneyLeg, RouteRecord, RouteStop,
    TransitReservationRecord, VehicleMode, VehicleRecord, VehicleStateKind,
};

use super::{ColonyId, ReservationId, Revision, RuleError};
use crate::{Coord, EntityId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainerRecord {
    pub entity: EntityId,
    pub colony: ColonyId,
    pub location: Coord,
    pub owner: Option<EntityId>,
    pub allowed_defs: Vec<String>,
    pub capacity: u32,
    pub reserved_in: u32,
    pub cooled: bool,
    pub target_levels: Vec<(String, u32)>,
    pub revision: Revision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LotLocation {
    Ground(Coord),
    Container(EntityId),
    Carried(EntityId),
    Escrow(u64),
    Vehicle(EntityId),
}

/// Conserved physical item stack with single authoritative custody location (`contracts.md` §3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemLotRecord {
    pub entity: EntityId,
    pub definition: String,
    pub quantity: u32,
    pub quality: u16,
    /// `0..=1000`; `0` triggers single spoilage-to-waste conversion.
    pub freshness: u16,
    /// Fractional tick remainder so cooled storage (`<= 5°C`) halves loss deterministically.
    pub decay_rem: u16,
    pub location: LotLocation,
    pub reserved_qty: u32,
    pub revision: Revision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeStateKind {
    Queued,
    Reserving,
    Fetching,
    Ready,
    Working,
    OutputBlocked,
    Completed,
    Canceled,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeOrderRecord {
    pub order_id: u64,
    pub station: EntityId,
    pub recipe_def: String,
    pub stock_mode: bool,
    pub target_count: u32,
    pub priority: u8,
    pub state: RecipeStateKind,
    /// Refundable recipe input lots held in escrow (excludes operating fuel/energy/tool wear).
    pub escrow_lots: Vec<EntityId>,
    pub operating_energy_spent: u64,
    pub operating_fuel_spent: u32,
    pub work_done: u32,
    pub work_required: u32,
    pub revision: Revision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferRequest {
    pub actor: EntityId,
    pub colony: ColonyId,
    pub source_lot: EntityId,
    pub destination: LotLocation,
    pub quantity: u32,
    pub expected_lot_rev: Revision,
    pub expected_dest_rev: Option<Revision>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferPlan {
    pub reservation: ReservationId,
    pub source_lot: EntityId,
    pub destination: LotLocation,
    pub quantity: u32,
    pub lot_rev: Revision,
    pub dest_rev: Option<Revision>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub transfer_id: u64,
    pub source_lot: EntityId,
    pub result_lot: EntityId,
    pub quantity: u32,
    pub applied_tick: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    Generator,
    Consumer,
    Battery,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerNodeRecord {
    pub entity: EntityId,
    pub network_id: u64,
    pub kind: PowerKind,
    /// Watts produced (Generator), demanded (Consumer), or max charge/discharge rate (Battery).
    pub capacity: u64,
    pub stored: u64,
    pub max_storage: u64,
    /// `1` = highest priority consumer during brownout curtailment.
    pub priority: u8,
    pub condition: u16,
    pub fueled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PowerAllocation {
    pub generated: u64,
    pub battery_discharged: u64,
    pub battery_charged: u64,
    pub consumer_allocs: Vec<(EntityId, u64)>,
    pub curtailed: Vec<EntityId>,
}

/// Deterministic, strictly-conserving utility power allocation (`contracts.md` §7).
pub fn allocate_power(nodes: &mut [PowerNodeRecord]) -> Result<PowerAllocation, RuleError> {
    let mut alloc = PowerAllocation::default();
    let mut supply = 0u64;
    for n in nodes.iter() {
        if n.kind == PowerKind::Generator && n.condition > 0 && n.fueled {
            supply = supply.checked_add(n.capacity).ok_or(RuleError::Overflow)?;
        }
    }
    alloc.generated = supply;

    // Sort consumer indices by (priority ASC, entity ID ASC) for deterministic brownout order.
    let mut consumer_idx: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.kind == PowerKind::Consumer && n.condition > 0)
        .map(|(i, _)| i)
        .collect();
    consumer_idx.sort_by_key(|&i| (nodes[i].priority, nodes[i].entity.get()));

    let mut remaining = supply;
    for idx in consumer_idx {
        let demand = nodes[idx].capacity;
        let entity = nodes[idx].entity;
        if remaining >= demand {
            remaining -= demand;
            alloc.consumer_allocs.push((entity, demand));
        } else {
            // Try drawing shortfall from batteries without ever going negative.
            let mut needed = demand - remaining;
            let mut drawn = 0u64;
            for b in nodes
                .iter_mut()
                .filter(|n| n.kind == PowerKind::Battery && n.condition > 0)
            {
                let take = needed.min(b.stored).min(b.capacity);
                b.stored -= take;
                drawn += take;
                needed -= take;
                if needed == 0 {
                    break;
                }
            }
            if needed == 0 {
                alloc.battery_discharged += drawn;
                remaining = 0;
                alloc.consumer_allocs.push((entity, demand));
            } else {
                // Refund partial battery draw (atomic all-or-curtail per machine).
                let mut refund = drawn;
                for b in nodes
                    .iter_mut()
                    .filter(|n| n.kind == PowerKind::Battery && n.condition > 0)
                {
                    let room = b.max_storage.saturating_sub(b.stored);
                    let back = refund.min(room);
                    b.stored += back;
                    refund -= back;
                }
                alloc.curtailed.push(entity);
            }
        }
    }

    // Store surplus generation in batteries up to max_storage and charge rate.
    for b in nodes
        .iter_mut()
        .filter(|n| n.kind == PowerKind::Battery && n.condition > 0)
    {
        if remaining == 0 {
            break;
        }
        let room = b.max_storage.saturating_sub(b.stored);
        let charge = remaining.min(room).min(b.capacity);
        b.stored += charge;
        remaining -= charge;
        alloc.battery_charged += charge;
    }
    Ok(alloc)
}
