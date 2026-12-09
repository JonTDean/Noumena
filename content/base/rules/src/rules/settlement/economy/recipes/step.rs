//! Atomic recipe order progression: stock-target gating, escrow reservation, work, and emission.

use super::super::{EconomyState, SerLoc};
use noumena_mod_sdk::{
    EntityId,
    schema::settlement::{
        Revision, RuleError,
        economy::{LotLocation, RecipeStateKind, TransferRequest},
    },
};

impl EconomyState {
    /// Advances a recipe order by `work_delta` units with strict escrow, power, stock-target, and
    /// output-capacity checks (`S03`, `S07`).
    pub fn step_recipe_order(
        &mut self,
        order_id: u64,
        work_delta: u32,
        powered: bool,
        tick: u64,
    ) -> Result<RecipeStateKind, RuleError> {
        let Some(order) = self.orders.get(&order_id).cloned() else {
            return Err(RuleError::NotFound);
        };
        if matches!(
            order.state_kind(),
            RecipeStateKind::Completed | RecipeStateKind::Canceled | RecipeStateKind::Failed
        ) {
            return Ok(order.state_kind());
        }
        let def = self
            .recipes
            .get(&order.recipe_def)
            .ok_or(RuleError::InvalidDefinition)?
            .clone();

        // Stock-target stop check including in-flight working output (`validation.md` S03).
        if order.stock_mode
            && order.escrow_lots.is_empty()
            && let Some((primary_out, out_qty)) = def.outputs.first()
        {
            let current = self.total_stock(primary_out);
            let in_flight: u64 = self
                .orders
                .values()
                .filter(|o| o.recipe_def == order.recipe_def && !o.escrow_lots.is_empty())
                .count() as u64
                * u64::from(*out_qty);
            if current + in_flight >= u64::from(order.target_count) {
                return Ok(RecipeStateKind::Queued);
            }
        }

        // Phase 1: Escrow all required inputs atomically before work starts.
        if order.escrow_lots.is_empty() {
            let mut planned = Vec::new();
            for (in_def, qty) in &def.inputs {
                let candidate = self
                    .lots
                    .values()
                    .find(|l| {
                        l.definition == *in_def
                            && !matches!(l.location, SerLoc::Escrow(_))
                            && l.quantity.saturating_sub(l.reserved_qty) >= *qty
                    })
                    .map(|l| (l.id, l.revision));
                let Some((lid, rev)) = candidate else {
                    if let Some(o) = self.orders.get_mut(&order_id) {
                        o.last_deficit = Some(in_def.clone());
                    }
                    return Err(RuleError::MissingInput);
                };
                planned.push((lid, rev, *qty));
            }
            let mut escrowed = Vec::new();
            for (lid, rev, qty) in planned {
                let plan = self.reserve_transfer(&TransferRequest {
                    actor: EntityId::new(order.station).expect("non-zero entity id"),
                    colony: noumena_mod_sdk::schema::settlement::ColonyId(1),
                    source_lot: EntityId::new(lid).expect("non-zero entity id"),
                    destination: LotLocation::Escrow(order_id),
                    quantity: qty,
                    expected_lot_rev: Revision(rev),
                    expected_dest_rev: None,
                })?;
                let rcpt = self.commit_transfer(&plan, tick)?;
                escrowed.push(rcpt.result_lot.get());
            }
            if let Some(o) = self.orders.get_mut(&order_id) {
                o.escrow_lots = escrowed;
                o.state = 4; // Working
                o.last_deficit = None;
                o.revision += 1;
            }
        }

        // Phase 2: Power check & work progress (records operating energy separately from escrow).
        if def.operating_watts > 0 && !powered {
            return Err(RuleError::NoPower);
        }
        if let Some(o) = self.orders.get_mut(&order_id) {
            o.work_done = o.work_done.saturating_add(work_delta);
            o.operating_energy_spent = o
                .operating_energy_spent
                .saturating_add(def.operating_watts * u64::from(work_delta));
            o.revision += 1;
            if o.work_done < o.work_required {
                return Ok(RecipeStateKind::Working);
            }
        }

        // Phase 3: Check output container capacity BEFORE consuming escrow (`S03`/`S07`).
        let total_out: u32 = def.outputs.iter().map(|(_, q)| *q).sum();
        let used = self.container_used(order.output_container);
        let cap = self
            .containers
            .get(&order.output_container)
            .map_or(0, |c| c.capacity);
        if used.saturating_add(total_out) > cap {
            if let Some(o) = self.orders.get_mut(&order_id) {
                o.state = 5; // OutputBlocked
            }
            return Err(RuleError::NoCapacity);
        }

        // Phase 4: Consume escrowed inputs and emit outputs atomically.
        let escrow = self.orders[&order_id].escrow_lots.clone();
        for lid in escrow {
            if let Some(lot) = self.lots.remove(&lid) {
                *self.total_consumed.entry(lot.definition).or_default() += u64::from(lot.quantity);
            }
        }
        for (out_def, qty) in &def.outputs {
            self.spawn_lot_raw(
                out_def,
                *qty,
                LotLocation::Container(
                    EntityId::new(order.output_container).expect("non-zero entity id"),
                ),
            );
            *self.total_produced.entry(out_def.clone()).or_default() += u64::from(*qty);
        }
        if let Some(o) = self.orders.get_mut(&order_id) {
            o.escrow_lots.clear();
            o.work_done = 0;
            o.completed_count += 1;
            if !o.stock_mode && o.completed_count >= o.target_count {
                o.state = 6; // Completed
                return Ok(RecipeStateKind::Completed);
            }
            o.state = 0; // Ready for next repeat/stock check
        }
        Ok(RecipeStateKind::Queued)
    }
}
