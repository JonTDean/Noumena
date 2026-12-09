//! Physical goods, filtered containers, atomic conservation transfers, freshness & crops (`T02`, `T07`, `T09`).

mod lifecycle;
pub mod power;
pub mod recipes;
mod transfer;
pub mod transit;

pub use power::PowerGridState;
pub use recipes::{RecipeDef, RecipeOrderData, canonical_recipes};
pub use transit::TransitState;

use noumena_mod_sdk::{
    Coord,
    schema::settlement::{ColonyId, economy::LotLocation},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SerLoc {
    Ground([i32; 3]),
    Container(u64),
    Carried(u64),
    Escrow(u64),
    Vehicle(u64),
}

impl From<LotLocation> for SerLoc {
    fn from(l: LotLocation) -> Self {
        match l {
            LotLocation::Ground(c) => Self::Ground([c.x, c.y, c.z]),
            LotLocation::Container(e) => Self::Container(e.get()),
            LotLocation::Carried(e) => Self::Carried(e.get()),
            LotLocation::Escrow(id) => Self::Escrow(id),
            LotLocation::Vehicle(e) => Self::Vehicle(e.get()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerData {
    pub id: u64,
    pub colony: u64,
    pub location: [i32; 3],
    pub allowed_defs: Vec<String>,
    pub capacity: u32,
    pub reserved_in: u32,
    pub cooled: bool,
    pub target_levels: BTreeMap<String, u32>,
    pub revision: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LotData {
    pub id: u64,
    pub definition: String,
    pub quantity: u32,
    pub quality: u16,
    pub freshness: u16,
    pub decay_rem: u16,
    pub location: SerLoc,
    pub reserved_qty: u32,
    pub revision: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CropPlot {
    pub coord: [i32; 3],
    pub crop_def: String,
    pub growth_permille: u16,
    pub yield_qty: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EconomyState {
    pub next_id: u64,
    pub next_res_id: u64,
    pub next_transfer_id: u64,
    pub containers: BTreeMap<u64, ContainerData>,
    pub lots: BTreeMap<u64, LotData>,
    /// Single-use active reservation tokens (`reservation_id -> (lot_id, qty, dest)`).
    pub active_reservations: BTreeMap<u64, (u64, u32, SerLoc)>,
    pub consumed_reservations: BTreeSet<u64>,
    pub recipes: BTreeMap<String, RecipeDef>,
    pub orders: BTreeMap<u64, RecipeOrderData>,
    pub crops: BTreeMap<[i32; 3], CropPlot>,
    pub power: PowerGridState,
    pub transit: TransitState,
    /// Authoritative ledger counters for strict mass/quantity conservation auditing.
    pub total_seeded: BTreeMap<String, u64>,
    pub total_produced: BTreeMap<String, u64>,
    pub total_consumed: BTreeMap<String, u64>,
    pub total_spoiled: u64,
}

impl EconomyState {
    #[must_use]
    pub fn with_base_recipes() -> Self {
        let mut s = Self::default();
        for r in canonical_recipes() {
            s.recipes.insert(r.definition.clone(), r);
        }
        s
    }

    pub fn add_container(
        &mut self,
        colony: ColonyId,
        location: Coord,
        capacity: u32,
        cooled: bool,
        allowed_defs: Vec<String>,
    ) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.containers.insert(
            id,
            ContainerData {
                id,
                colony: colony.0,
                location: [location.x, location.y, location.z],
                allowed_defs,
                capacity,
                reserved_in: 0,
                cooled,
                target_levels: BTreeMap::new(),
                revision: 1,
            },
        );
        id
    }

    /// Seeds initial fixture inventory and logs it separately from in-game creation (`validation.md` §2).
    pub fn seed_lot(&mut self, def: &str, qty: u32, loc: LotLocation) -> u64 {
        let id = self.spawn_lot_raw(def, qty, loc);
        *self.total_seeded.entry(def.to_owned()).or_default() += u64::from(qty);
        id
    }

    pub(crate) fn spawn_lot_raw(&mut self, def: &str, qty: u32, loc: LotLocation) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.lots.insert(
            id,
            LotData {
                id,
                definition: def.to_owned(),
                quantity: qty,
                quality: 500,
                freshness: 1000,
                decay_rem: 0,
                location: loc.into(),
                reserved_qty: 0,
                revision: 1,
            },
        );
        id
    }

    #[must_use]
    pub fn container_used(&self, container_id: u64) -> u32 {
        self.lots
            .values()
            .filter(|l| l.location == SerLoc::Container(container_id))
            .map(|l| l.quantity)
            .sum()
    }

    #[must_use]
    pub fn total_stock(&self, def: &str) -> u64 {
        self.lots
            .values()
            .filter(|l| l.definition == def)
            .map(|l| u64::from(l.quantity))
            .sum()
    }
}
