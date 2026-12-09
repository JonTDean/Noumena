//! Colony recruitment, adoption, calendar aging, and avatar succession (`T14`, `S05`).

use super::super::{KinshipData, PeopleState};
use noumena_mod_sdk::schema::settlement::{ColonyId, RuleError, people::LifeStage};

impl PeopleState {
    /// Explicit recruitment requiring household capacity check (`S05`).
    pub fn accept_recruit(
        &mut self,
        colony: ColonyId,
        name: &str,
        calling: u8,
        household_id: u64,
    ) -> Result<u64, RuleError> {
        let hh = self
            .households
            .get(&household_id)
            .ok_or(RuleError::NotFound)?;
        if hh.members.len() >= usize::from(hh.capacity) {
            return Err(RuleError::NoCapacity);
        }
        let pid = self.spawn_resident(colony, name, LifeStage::Adult, calling, [32, 32, 16], false);
        if let Some(hh_mut) = self.households.get_mut(&household_id) {
            hh_mut.members.push(pid);
        }
        Ok(pid)
    }

    /// Explicit adoption requiring adult guardian & household capacity checks (`S05`).
    pub fn accept_adoption(
        &mut self,
        child: u64,
        guardian: u64,
        household_id: u64,
        tick: u64,
    ) -> Result<(), RuleError> {
        let g = self.pawns.get(&guardian).ok_or(RuleError::NotFound)?;
        if !g.alive || !g.is_adult() {
            return Err(RuleError::NoAccess);
        }
        let hh = self
            .households
            .get_mut(&household_id)
            .ok_or(RuleError::NotFound)?;
        if !hh.members.contains(&child) && hh.members.len() >= usize::from(hh.capacity) {
            return Err(RuleError::NoCapacity);
        }
        if !hh.members.contains(&child) {
            hh.members.push(child);
        }
        if !hh.guardians.contains(&guardian) {
            hh.guardians.push(guardian);
        }
        self.kinships.push(KinshipData {
            a: guardian,
            b: child,
            kind: 3, // Adopted
            start_tick: tick,
            saved_affection: 200,
            saved_trust: 200,
        });
        Ok(())
    }

    /// Advances colony calendar by `days`, crossing birthday & child->adult boundaries (`S05`).
    pub fn advance_days(&mut self, days: u32) {
        self.current_day = self.current_day.saturating_add(days);
        for p in self.pawns.values_mut() {
            if p.alive
                && p.life_stage == 0
                && self.current_day.saturating_sub(p.birth_day) >= p.adult_age_days
            {
                p.life_stage = 1; // Adult
                p.revision += 1;
            }
        }
    }

    /// Explicitly selects a living colony member as Avatar successor after hero death (`S05`).
    pub fn select_successor(&mut self, pawn: u64) -> Result<(), RuleError> {
        let p = self.pawns.get(&pawn).ok_or(RuleError::NotFound)?;
        if !p.alive || !p.is_adult() {
            return Err(RuleError::Incapacitated);
        }
        self.active_avatar = Some(pawn);
        self.successor_prompt_needed = false;
        Ok(())
    }
}
