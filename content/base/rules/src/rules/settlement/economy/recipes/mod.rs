//! Unified workshop/blueprint recipes, stock targets, escrow conservation & automation (`T08`, `T21`).

mod catalog;
mod step;

pub use catalog::canonical_recipes;

use super::{EconomyState, SerLoc};
use noumena_mod_sdk::schema::settlement::{RuleError, economy::RecipeStateKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecipeDef {
    pub definition: String,
    pub station_def: String,
    pub inputs: Vec<(String, u32)>,
    pub outputs: Vec<(String, u32)>,
    pub work_units: u32,
    pub operating_watts: u64,
    pub required_research: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecipeOrderData {
    pub order_id: u64,
    pub station: u64,
    pub output_container: u64,
    pub recipe_def: String,
    pub stock_mode: bool,
    pub target_count: u32,
    pub completed_count: u32,
    pub state: u8,
    pub escrow_lots: Vec<u64>,
    pub operating_energy_spent: u64,
    pub operating_fuel_spent: u32,
    pub work_done: u32,
    pub work_required: u32,
    pub last_deficit: Option<String>,
    pub revision: u64,
}

impl RecipeOrderData {
    #[must_use]
    pub const fn state_kind(&self) -> RecipeStateKind {
        match self.state {
            0 => RecipeStateKind::Queued,
            1 => RecipeStateKind::Reserving,
            2 => RecipeStateKind::Fetching,
            3 => RecipeStateKind::Ready,
            4 => RecipeStateKind::Working,
            5 => RecipeStateKind::OutputBlocked,
            6 => RecipeStateKind::Completed,
            7 => RecipeStateKind::Canceled,
            _ => RecipeStateKind::Failed,
        }
    }
}

impl EconomyState {
    pub fn queue_recipe(
        &mut self,
        station: u64,
        output_container: u64,
        recipe_def: &str,
        target_count: u32,
        stock_mode: bool,
        unlocked_research: &[String],
    ) -> Result<u64, RuleError> {
        let def = self
            .recipes
            .get(recipe_def)
            .ok_or(RuleError::InvalidDefinition)?
            .clone();
        if let Some(req) = &def.required_research
            && !unlocked_research.contains(req)
        {
            return Err(RuleError::NoAccess);
        }
        self.next_id += 1;
        let oid = self.next_id;
        self.orders.insert(
            oid,
            RecipeOrderData {
                order_id: oid,
                station,
                output_container,
                recipe_def: def.definition,
                stock_mode,
                target_count,
                completed_count: 0,
                state: 0,
                escrow_lots: Vec::new(),
                operating_energy_spent: 0,
                operating_fuel_spent: 0,
                work_done: 0,
                work_required: def.work_units,
                last_deficit: None,
                revision: 1,
            },
        );
        Ok(oid)
    }

    /// Cancels an order, refunding ONLY escrowed recipe inputs to `refund_container` while
    /// preserving spent operating fuel/energy in the ledger (`contracts.md` §10).
    pub fn cancel_recipe(
        &mut self,
        order_id: u64,
        refund_container: u64,
    ) -> Result<u32, RuleError> {
        let o = self.orders.get_mut(&order_id).ok_or(RuleError::NotFound)?;
        if matches!(
            o.state_kind(),
            RecipeStateKind::Canceled | RecipeStateKind::Completed
        ) {
            return Ok(0);
        }
        let escrow = std::mem::take(&mut o.escrow_lots);
        o.state = 7; // Canceled
        o.revision += 1;
        let mut refunded = 0u32;
        for lid in escrow {
            if let Some(lot) = self.lots.get_mut(&lid) {
                lot.location = SerLoc::Container(refund_container);
                lot.revision += 1;
                refunded += lot.quantity;
            }
        }
        Ok(refunded)
    }
}
