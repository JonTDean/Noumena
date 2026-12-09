//! Bounded social graph, durable kinship/partnerships, beliefs, and institutions (`T11`, `T12`).

mod facts;

use super::PeopleState;
use noumena_mod_sdk::schema::settlement::RuleError;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EdgeData {
    pub from: u64,
    pub to: u64,
    pub affection: i16,
    pub trust: i16,
    pub respect: i16,
    pub attraction: i16,
    pub obligation: i16,
    pub grievance: i16,
    pub distinct_episodes: u32,
    pub last_interaction_tick: u64,
    pub importance: u16,
}

impl EdgeData {
    #[must_use]
    pub const fn is_friend(&self) -> bool {
        self.affection >= 300 && self.trust >= 200 && self.distinct_episodes >= 3
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KinshipData {
    pub a: u64,
    pub b: u64,
    pub kind: u8,
    pub start_tick: u64,
    pub saved_affection: i16,
    pub saved_trust: i16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PartnershipData {
    pub a: u64,
    pub b: u64,
    pub active: bool,
    pub start_tick: u64,
    pub end_tick: Option<u64>,
    pub consent_a: u64,
    pub consent_b: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BeliefData {
    pub primary_tradition: Option<String>,
    pub value_weights: Vec<(String, i16)>,
    pub last_practice_tick: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HouseholdData {
    pub id: u64,
    pub colony: u64,
    pub name: String,
    pub members: Vec<u64>,
    pub guardians: Vec<u64>,
    pub capacity: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstitutionData {
    pub id: u64,
    pub colony: u64,
    pub name: String,
    pub doctrine_def: Option<String>,
    pub members: Vec<(u64, String)>,
    pub pending_proposals: Vec<u64>,
    pub practice_hour: u8,
}

impl PeopleState {
    /// Forms a mutual adult partnership (`contracts.md` §4): both adults, both attraction >= 400.
    pub fn accept_partnership(&mut self, a: u64, b: u64, tick: u64) -> Result<(), RuleError> {
        if a == b {
            return Err(RuleError::InvalidDefinition);
        }
        let pa = self.pawns.get(&a).ok_or(RuleError::NotFound)?;
        let pb = self.pawns.get(&b).ok_or(RuleError::NotFound)?;
        if !pa.alive || !pb.alive || !pa.is_adult() || !pb.is_adult() {
            return Err(RuleError::NoAccess);
        }
        let ab = self.edges.get(&(a, b)).ok_or(RuleError::NoAccess)?;
        let ba = self.edges.get(&(b, a)).ok_or(RuleError::NoAccess)?;
        if ab.attraction < 400 || ba.attraction < 400 {
            return Err(RuleError::NoAccess);
        }
        self.next_event_id += 2;
        let (ca, cb) = (self.next_event_id - 1, self.next_event_id);
        self.partnerships.push(PartnershipData {
            a: a.min(b),
            b: a.max(b),
            active: true,
            start_tick: tick,
            end_tick: None,
            consent_a: ca,
            consent_b: cb,
        });
        Ok(())
    }

    pub fn end_partnership(&mut self, a: u64, b: u64, tick: u64) -> Result<(), RuleError> {
        let (lo, hi) = (a.min(b), a.max(b));
        let p = self
            .partnerships
            .iter_mut()
            .find(|p| p.a == lo && p.b == hi && p.active)
            .ok_or(RuleError::NotFound)?;
        p.active = false;
        p.end_tick = Some(tick);
        Ok(())
    }

    /// Explicitly approves an institution membership change (`S04`).
    pub fn accept_membership(&mut self, pawn: u64, inst_id: u64) -> Result<(), RuleError> {
        if !self.pawns.contains_key(&pawn) {
            return Err(RuleError::NotFound);
        }
        let inst = self
            .institutions
            .get_mut(&inst_id)
            .ok_or(RuleError::NotFound)?;
        inst.pending_proposals.retain(|&p| p != pawn);
        if !inst.members.iter().any(|(p, _)| *p == pawn) {
            inst.members.push((pawn, "member".into()));
        }
        Ok(())
    }
}
