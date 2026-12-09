//! Atomic reservation-checked physical lot transfers (`T07`).

use super::{EconomyState, LotData, SerLoc};
use noumena_mod_sdk::{
    EntityId,
    schema::settlement::{
        ReservationId, Revision, RuleError,
        economy::{LotLocation, Receipt, TransferPlan, TransferRequest},
    },
};

impl EconomyState {
    pub fn reserve_transfer(&mut self, req: &TransferRequest) -> Result<TransferPlan, RuleError> {
        if req.quantity == 0 {
            return Err(RuleError::MissingInput);
        }
        let lot = self
            .lots
            .get(&req.source_lot.get())
            .ok_or(RuleError::NotFound)?;
        if lot.revision != req.expected_lot_rev.0 {
            return Err(RuleError::StaleRevision);
        }
        if lot.quantity.saturating_sub(lot.reserved_qty) < req.quantity {
            return Err(RuleError::MissingInput);
        }
        let def = lot.definition.clone();
        let mut dest_rev = None;
        if let LotLocation::Container(cid) = req.destination {
            let used = self.container_used(cid.get());
            let c = self.containers.get(&cid.get()).ok_or(RuleError::NotFound)?;
            if let Some(exp) = req.expected_dest_rev
                && c.revision != exp.0
            {
                return Err(RuleError::StaleRevision);
            }
            if !c.allowed_defs.is_empty() && !c.allowed_defs.contains(&def) {
                return Err(RuleError::NoAccess);
            }
            if used
                .saturating_add(c.reserved_in)
                .saturating_add(req.quantity)
                > c.capacity
            {
                return Err(RuleError::NoCapacity);
            }
            dest_rev = Some(Revision(c.revision));
        }
        self.next_res_id += 1;
        let res_id = self.next_res_id;
        if let Some(lot_mut) = self.lots.get_mut(&req.source_lot.get()) {
            lot_mut.reserved_qty += req.quantity;
        }
        if let LotLocation::Container(cid) = req.destination
            && let Some(c) = self.containers.get_mut(&cid.get())
        {
            c.reserved_in += req.quantity;
        }
        self.active_reservations.insert(
            res_id,
            (req.source_lot.get(), req.quantity, req.destination.into()),
        );
        Ok(TransferPlan {
            reservation: ReservationId(res_id),
            source_lot: req.source_lot,
            destination: req.destination,
            quantity: req.quantity,
            lot_rev: req.expected_lot_rev,
            dest_rev,
        })
    }

    /// Commits a transfer plan atomically; replaying any consumed reservation returns `ExpiredReservation`.
    pub fn commit_transfer(
        &mut self,
        plan: &TransferPlan,
        tick: u64,
    ) -> Result<Receipt, RuleError> {
        let res_id = plan.reservation.0;
        if self.consumed_reservations.contains(&res_id) {
            return Err(RuleError::ExpiredReservation);
        }
        let &(src_id, qty, dst) = self
            .active_reservations
            .get(&res_id)
            .ok_or(RuleError::ExpiredReservation)?;
        let lot = self.lots.get(&src_id).ok_or(RuleError::NotFound)?;
        if lot.revision != plan.lot_rev.0 {
            return Err(RuleError::StaleRevision);
        }
        if let SerLoc::Container(cid) = dst {
            let c = self.containers.get(&cid).ok_or(RuleError::NotFound)?;
            if let Some(exp) = plan.dest_rev
                && c.revision != exp.0
            {
                return Err(RuleError::StaleRevision);
            }
            if self.container_used(cid).saturating_add(qty) > c.capacity {
                return Err(RuleError::NoCapacity);
            }
        }
        self.active_reservations.remove(&res_id);
        self.consumed_reservations.insert(res_id);
        if let SerLoc::Container(cid) = dst
            && let Some(c) = self.containers.get_mut(&cid)
        {
            c.reserved_in = c.reserved_in.saturating_sub(qty);
            c.revision += 1;
        }
        let result_lot = if lot.quantity == qty {
            let l = self.lots.get_mut(&src_id).expect("checked");
            l.reserved_qty = l.reserved_qty.saturating_sub(qty);
            l.location = dst;
            l.revision += 1;
            EntityId::new(src_id).expect("non-zero entity id")
        } else {
            let (def, qual, fresh) = (lot.definition.clone(), lot.quality, lot.freshness);
            let l = self.lots.get_mut(&src_id).expect("checked");
            l.quantity -= qty;
            l.reserved_qty = l.reserved_qty.saturating_sub(qty);
            l.revision += 1;
            self.next_id += 1;
            let split_id = self.next_id;
            self.lots.insert(
                split_id,
                LotData {
                    id: split_id,
                    definition: def,
                    quantity: qty,
                    quality: qual,
                    freshness: fresh,
                    decay_rem: 0,
                    location: dst,
                    reserved_qty: 0,
                    revision: 1,
                },
            );
            EntityId::new(split_id).expect("non-zero entity id")
        };
        self.next_transfer_id += 1;
        Ok(Receipt {
            transfer_id: self.next_transfer_id,
            source_lot: EntityId::new(src_id).expect("non-zero entity id"),
            result_lot,
            quantity: qty,
            applied_tick: tick,
        })
    }
}
