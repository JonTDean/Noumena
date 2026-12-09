//! Rail block reservation safety and vehicle passenger boarding/disembarking (`S08`).

use super::TransitState;
use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{
        ReservationId, RuleError,
        economy::{BlockLease, BlockRequest},
    },
};

impl TransitState {
    /// Reserves both occupied and committed ahead rail block; refuses collisions or no-refuge dispatch (`S08`).
    pub fn reserve_blocks(&mut self, req: &BlockRequest) -> Result<BlockLease, RuleError> {
        if !req.has_clear_refuge {
            return Err(RuleError::NoRoute);
        }
        let train = req.train.get();
        for blk in [req.occupied_block, req.next_block] {
            if let Some(&holder) = self.block_holders.get(&blk)
                && holder != train
            {
                return Err(RuleError::Occupied);
            }
        }
        self.block_holders.insert(req.occupied_block, train);
        self.block_holders.insert(req.next_block, train);
        if let Some(v) = self.vehicles.get_mut(&train) {
            v.occupied_block = Some(req.occupied_block);
            v.ahead_block = Some(req.next_block);
        }
        self.next_block_lease += 1;
        Ok(BlockLease {
            id: ReservationId(self.next_block_lease),
            train: req.train,
            blocks: vec![req.occupied_block, req.next_block],
            expires_tick: req.tick + 600,
        })
    }

    /// Releases tail block ONLY once train clears into `new_occupied` (`contracts.md` §7).
    pub fn release_tail_block(&mut self, train: u64, cleared_block: u64) {
        if self.block_holders.get(&cleared_block) == Some(&train) {
            self.block_holders.remove(&cleared_block);
        }
    }

    /// Refuses removal of occupied or committed rail infrastructure (`S08`).
    pub fn remove_rail_block(&mut self, block_id: u64) -> Result<(), RuleError> {
        if self.block_holders.contains_key(&block_id) {
            return Err(RuleError::Occupied);
        }
        self.rail_blocks.remove(&block_id);
        Ok(())
    }

    pub fn board_passenger(&mut self, vehicle_id: u64, pawn: EntityId) -> Result<(), RuleError> {
        let v = self
            .vehicles
            .get_mut(&vehicle_id)
            .ok_or(RuleError::NotFound)?;
        if v.driver == Some(pawn.get()) || v.passengers.contains(&pawn.get()) {
            return Ok(());
        }
        if v.passengers.len() >= usize::from(v.seat_capacity) {
            return Err(RuleError::NoCapacity);
        }
        v.passengers.push(pawn.get());
        v.revision += 1;
        Ok(())
    }

    pub fn disembark_passenger(
        &mut self,
        vehicle_id: u64,
        pawn: EntityId,
    ) -> Result<Coord, RuleError> {
        let v = self
            .vehicles
            .get_mut(&vehicle_id)
            .ok_or(RuleError::NotFound)?;
        v.passengers.retain(|&p| p != pawn.get());
        v.revision += 1;
        Ok(Coord {
            x: v.position[0],
            y: v.position[1],
            z: v.position[2],
        })
    }
}
