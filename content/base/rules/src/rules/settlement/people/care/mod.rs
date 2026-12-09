//! Playable care loop (grace/damage timers, treatment, incapacity, death) & population (`T13`, `T14`).

mod population;

use super::PeopleState;
use noumena_mod_sdk::schema::settlement::{
    RuleError,
    people::{HealthCause, HealthRecord},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TreatmentData {
    pub caregiver: u64,
    pub bed: Option<u64>,
    pub remaining_ticks: u64,
    pub supply_consumed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HealthData {
    pub entity: u64,
    pub hp: u8,
    /// `cause_code -> elapsed_exposure_ticks` (0=Starvation, 1=Hypothermia, 2=Hyperthermia, 3=Injury).
    pub cause_timers: BTreeMap<u8, u64>,
    pub recovery_accum: u64,
    pub treatment: Option<TreatmentData>,
    pub revision: u64,
}

impl HealthData {
    #[must_use]
    pub fn healthy(entity: u64) -> Self {
        Self {
            entity,
            hp: 100,
            cause_timers: BTreeMap::new(),
            recovery_accum: 0,
            treatment: None,
            revision: 1,
        }
    }

    #[must_use]
    pub const fn is_incapacitated(&self) -> bool {
        self.hp <= HealthRecord::INCAPACITATED_HP
    }
}

pub fn cause_code(c: HealthCause) -> u8 {
    match c {
        HealthCause::Starvation => 0,
        HealthCause::Hypothermia => 1,
        HealthCause::Hyperthermia => 2,
        HealthCause::Injury => 3,
    }
}

impl PeopleState {
    /// Steps one pawn's persisted exposure/hunger grace & damage timers (`validation.md` S05):
    /// - Zero damage before `7,200 + 600 = 7,800` ticks.
    /// - Distinct active causes sum explicitly (never merged away).
    /// - Recovery ticks every `600` ticks when fed & rested without active causes.
    pub fn step_health(
        &mut self,
        pawn_id: u64,
        dt: u64,
        active_causes: &[HealthCause],
        fed_and_rested: bool,
    ) -> u8 {
        let Some(h) = self.health.get_mut(&pawn_id) else {
            return 0;
        };
        if h.hp == 0 {
            return 0;
        }
        let active_codes: Vec<u8> = active_causes.iter().map(|&c| cause_code(c)).collect();
        h.cause_timers.retain(|code, _| active_codes.contains(code));

        let mut total_dmg = 0u8;
        for &code in &active_codes {
            let prev = h.cause_timers.get(&code).copied().unwrap_or(0);
            let next = prev.saturating_add(dt);
            h.cause_timers.insert(code, next);
            // Count threshold crossings at 7,800, 8,400, 9,000, ...
            let prev_hits =
                prev.saturating_sub(HealthRecord::GRACE_TICKS) / HealthRecord::DAMAGE_INTERVAL;
            let next_hits =
                next.saturating_sub(HealthRecord::GRACE_TICKS) / HealthRecord::DAMAGE_INTERVAL;
            let hits = next_hits.saturating_sub(prev_hits).min(100) as u8;
            total_dmg = total_dmg.saturating_add(hits);
        }

        if total_dmg > 0 {
            h.hp = h.hp.saturating_sub(total_dmg);
            h.recovery_accum = 0;
            h.revision += 1;
        } else if active_codes.is_empty() && fed_and_rested && h.hp < 100 {
            let rate = if h.treatment.is_some() { 2 } else { 1 };
            h.recovery_accum = h.recovery_accum.saturating_add(dt * rate);
            let heal = (h.recovery_accum / HealthRecord::RECOVERY_INTERVAL) as u8;
            if heal > 0 {
                h.recovery_accum %= HealthRecord::RECOVERY_INTERVAL;
                h.hp = h.hp.saturating_add(heal).min(100);
                h.revision += 1;
            }
        }

        if let Some(t) = &mut h.treatment {
            t.remaining_ticks = t.remaining_ticks.saturating_sub(dt);
            if t.remaining_ticks == 0 {
                h.treatment = None;
            }
        }

        let hp = h.hp;
        if hp == 0 {
            if let Some(p) = self.pawns.get_mut(&pawn_id) {
                p.alive = false;
                p.explicit_order_id = None;
                p.explicit_hold = false;
                p.revision += 1;
            }
            if self.active_avatar == Some(pawn_id) {
                self.active_avatar = None;
                self.successor_prompt_needed = true;
            }
        }
        hp
    }

    /// Starts one 3,600-tick treatment course (consumes exactly 1 supply at commencement, `S05`).
    pub fn start_treatment(
        &mut self,
        patient: u64,
        caregiver: u64,
        bed: Option<u64>,
        has_supply: bool,
    ) -> Result<bool, RuleError> {
        if !has_supply {
            return Err(RuleError::MissingInput);
        }
        let h = self.health.get_mut(&patient).ok_or(RuleError::NotFound)?;
        if h.treatment.is_some() {
            return Ok(false); // Course already active; do not consume another supply.
        }
        h.treatment = Some(TreatmentData {
            caregiver,
            bed,
            remaining_ticks: HealthRecord::TREATMENT_DURATION,
            supply_consumed: true,
        });
        h.revision += 1;
        Ok(true)
    }
}
