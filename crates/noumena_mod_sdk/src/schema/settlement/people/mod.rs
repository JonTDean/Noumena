//! v0.5 Living Settlements People schemas: identity, skills, agency, health, care, and research.

pub mod decision;
pub mod social;

pub use decision::{ActionCandidate, Decision, DecisionContext, choose_action};
pub use social::{
    BeliefState, FactEvent, HouseholdRecord, InstitutionKind, InstitutionRecord, KinshipKind,
    KinshipRecord, MembershipRecord, MemoryRecord, PartnershipRecord, PartnershipStatus,
    SocialEdge,
};

use super::{ColonyId, ReasonCode, Revision};
use crate::EntityId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LifeStage {
    Child,
    #[default]
    Adult,
    Elder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityRecord {
    pub entity: EntityId,
    pub colony: ColonyId,
    pub name: String,
    pub birth_day: u32,
    pub adult_age_days: u32,
    pub life_stage: LifeStage,
    pub appearance_ref: String,
    pub calling: u8,
    pub traits: Vec<String>,
    pub temperament: u16,
    pub interests: Vec<String>,
    pub alive: bool,
    pub revision: Revision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillEntry {
    pub definition: String,
    pub level: u8,
    pub xp: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillsRecord {
    pub entity: EntityId,
    pub entries: Vec<SkillEntry>,
}

/// Explicit player orders, work priorities (`0` disabled, `1` highest), schedule, and goals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgencyRecord {
    pub entity: EntityId,
    pub explicit_order_id: Option<u64>,
    pub explicit_order_def: Option<String>,
    pub explicit_hold: bool,
    pub work_priorities: Vec<(String, u8)>,
    pub schedule: [u8; 24],
    pub active_goals: Vec<String>,
    pub last_decision_reasons: Vec<ReasonCode>,
    pub revision: Revision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HealthCause {
    Starvation,
    Hypothermia,
    Hyperthermia,
    Injury,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreatmentPlan {
    pub caregiver: EntityId,
    pub bed: Option<EntityId>,
    pub started_tick: u64,
    pub remaining_ticks: u64,
    pub supply_consumed: bool,
}

/// Playable care loop state with persisted grace/damage timers (`validation.md` S05).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthRecord {
    pub entity: EntityId,
    /// `0..=100`; `<= 10` is incapacitated, `0` is dead.
    pub hp: u8,
    pub active_causes: Vec<(HealthCause, u64)>,
    pub recovery_accum_ticks: u64,
    pub treatment: Option<TreatmentPlan>,
    pub mobility_permille: u16,
    pub work_permille: u16,
    pub revision: Revision,
}

impl HealthRecord {
    pub const GRACE_TICKS: u64 = 7_200;
    pub const DAMAGE_INTERVAL: u64 = 600;
    pub const TREATMENT_DURATION: u64 = 3_600;
    pub const RECOVERY_INTERVAL: u64 = 600;
    pub const INCAPACITATED_HP: u8 = 10;

    #[must_use]
    pub fn healthy(entity: EntityId) -> Self {
        Self {
            entity,
            hp: 100,
            active_causes: Vec::new(),
            recovery_accum_ticks: 0,
            treatment: None,
            mobility_permille: 1000,
            work_permille: 1000,
            revision: Revision(1),
        }
    }

    #[must_use]
    pub const fn is_incapacitated(&self) -> bool {
        self.hp <= Self::INCAPACITATED_HP
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResearchProject {
    pub definition: String,
    pub prerequisites: Vec<String>,
    pub work_required: u32,
    pub work_done: u32,
    pub material_def: String,
    pub material_required: u32,
    pub material_spent: u32,
    pub unlocks: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResearchRecord {
    pub colony: ColonyId,
    pub unlocked: Vec<String>,
    pub selected: Option<String>,
    pub projects: Vec<ResearchProject>,
    pub revision: Revision,
}
