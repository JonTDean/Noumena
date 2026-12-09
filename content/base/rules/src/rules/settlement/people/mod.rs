//! People domain root: identity, bounded memories, witness-scoped fact queue & decision fairness (`T10`).

pub mod care;
mod decisions;
pub mod learning;
pub mod social;

pub use care::{HealthData, TreatmentData};
pub use learning::{ResearchData, ResearchProjectData};
pub use social::{
    BeliefData, EdgeData, HouseholdData, InstitutionData, KinshipData, PartnershipData,
};

use noumena_mod_sdk::schema::settlement::{ColonyId, people::LifeStage};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IdentityData {
    pub id: u64,
    pub colony: u64,
    pub name: String,
    pub birth_day: u32,
    pub adult_age_days: u32,
    pub life_stage: u8,
    pub calling: u8,
    pub position: [i32; 3],
    pub traits: Vec<String>,
    pub alive: bool,
    pub is_hero: bool,
    pub explicit_order_id: Option<u64>,
    pub explicit_order_def: Option<String>,
    pub explicit_hold: bool,
    pub work_priorities: BTreeMap<String, u8>,
    pub last_decision_tick: u64,
    pub revision: u64,
}

impl IdentityData {
    #[must_use]
    pub const fn stage(&self) -> LifeStage {
        match self.life_stage {
            0 => LifeStage::Child,
            2 => LifeStage::Elder,
            _ => LifeStage::Adult,
        }
    }

    #[must_use]
    pub const fn is_adult(&self) -> bool {
        self.life_stage >= 1
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryData {
    pub event_id: u64,
    pub kind_def: String,
    pub appraisal: i16,
    pub importance: u16,
    pub pinned: bool,
    pub created_tick: u64,
    pub expires_tick: Option<u64>,
    pub participants: Vec<u64>,
    pub repeat_count: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueuedFact {
    pub event_id: u64,
    pub tick: u64,
    pub source: u64,
    pub kind_def: String,
    pub participants: Vec<u64>,
    pub location: Option<[i32; 3]>,
    pub perception_radius: u16,
    pub institution_notice: Option<u64>,
    pub appraisal_hint: i16,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PeopleState {
    pub next_pawn_id: u64,
    pub next_event_id: u64,
    pub next_group_id: u64,
    pub current_day: u32,
    pub decision_cursor: usize,
    pub active_avatar: Option<u64>,
    pub successor_prompt_needed: bool,
    pub pawns: BTreeMap<u64, IdentityData>,
    pub skills: BTreeMap<u64, BTreeMap<String, (u8, u32)>>,
    pub memories: BTreeMap<u64, Vec<MemoryData>>,
    pub edges: BTreeMap<(u64, u64), EdgeData>,
    pub kinships: Vec<KinshipData>,
    pub partnerships: Vec<PartnershipData>,
    pub beliefs: BTreeMap<u64, BeliefData>,
    pub households: BTreeMap<u64, HouseholdData>,
    pub institutions: BTreeMap<u64, InstitutionData>,
    pub health: BTreeMap<u64, HealthData>,
    pub research: BTreeMap<u64, ResearchData>,
    pub fact_queue: VecDeque<QueuedFact>,
    pub facts_processed_total: u64,
    pub decisions_evaluated_total: u64,
}

impl PeopleState {
    pub fn spawn_resident(
        &mut self,
        colony: ColonyId,
        name: &str,
        stage: LifeStage,
        calling: u8,
        pos: [i32; 3],
        is_hero: bool,
    ) -> u64 {
        self.next_pawn_id += 1;
        let id = self.next_pawn_id;
        let life_stage = match stage {
            LifeStage::Child => 0,
            LifeStage::Adult => 1,
            LifeStage::Elder => 2,
        };
        self.pawns.insert(
            id,
            IdentityData {
                id,
                colony: colony.0,
                name: name.to_owned(),
                birth_day: 0,
                adult_age_days: 18,
                life_stage,
                calling,
                position: pos,
                traits: Vec::new(),
                alive: true,
                is_hero,
                explicit_order_id: None,
                explicit_order_def: None,
                explicit_hold: false,
                work_priorities: BTreeMap::from([("work".into(), 1)]),
                last_decision_tick: 0,
                revision: 1,
            },
        );
        self.health.insert(id, HealthData::healthy(id));
        self.beliefs.insert(id, BeliefData::default());
        if is_hero && self.active_avatar.is_none() {
            self.active_avatar = Some(id);
        }
        id
    }
}
