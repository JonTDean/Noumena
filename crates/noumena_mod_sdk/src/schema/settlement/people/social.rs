//! Bounded social graph, durable kinship/partnership ties, memories, beliefs, and institutions.

use super::super::{ColonyId, EventId, MAX_EDGES_PER_PAWN, Revision, RoomId};
use crate::{Coord, EntityId};

/// Directed active social edge (`from -> to`), bounded to 64 active edges per pawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocialEdge {
    pub from: EntityId,
    pub to: EntityId,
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

impl SocialEdge {
    #[must_use]
    pub const fn is_friend(&self) -> bool {
        self.affection >= 300 && self.trust >= 200 && self.distinct_episodes >= 3
    }
}

/// Deterministic eviction of ordinary edges past `MAX_EDGES_PER_PAWN` (never touches durable ties).
pub fn prune_ordinary_edges(edges: &mut Vec<SocialEdge>) {
    if edges.len() <= MAX_EDGES_PER_PAWN {
        return;
    }
    edges.sort_by(|a, b| {
        b.importance
            .cmp(&a.importance)
            .then_with(|| b.last_interaction_tick.cmp(&a.last_interaction_tick))
            .then_with(|| a.to.get().cmp(&b.to.get()))
    });
    edges.truncate(MAX_EDGES_PER_PAWN);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KinshipKind {
    ParentChild,
    GuardianWard,
    Sibling,
    Adopted,
}

/// Durable family tie preserved even if evicted from ordinary edge caches or after death.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KinshipRecord {
    pub a: EntityId,
    pub b: EntityId,
    pub kind: KinshipKind,
    pub start_tick: u64,
    pub end_tick: Option<u64>,
    pub saved_affection: i16,
    pub saved_trust: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartnershipStatus {
    Active,
    Ended,
}

/// Durable adult mutual partnership record with explicit consent event IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartnershipRecord {
    pub a: EntityId,
    pub b: EntityId,
    pub status: PartnershipStatus,
    pub start_tick: u64,
    pub end_tick: Option<u64>,
    pub consent_a: EventId,
    pub consent_b: EventId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryRecord {
    pub owner: EntityId,
    pub event_id: EventId,
    pub kind_def: String,
    pub appraisal: i16,
    pub importance: u16,
    pub pinned: bool,
    pub created_tick: u64,
    pub expires_tick: Option<u64>,
    pub participants: Vec<EntityId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembershipRecord {
    pub pawn: EntityId,
    pub institution: EntityId,
    pub role: String,
    pub commitment: u16,
    pub joined_tick: u64,
    pub pending_proposal: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeliefState {
    pub pawn: EntityId,
    pub primary_tradition: Option<String>,
    pub value_weights: Vec<(String, i16)>,
    pub last_practice_tick: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseholdRecord {
    pub entity: EntityId,
    pub colony: ColonyId,
    pub name: String,
    pub members: Vec<EntityId>,
    pub guardians: Vec<EntityId>,
    pub rooms: Vec<RoomId>,
    pub shared_containers: Vec<EntityId>,
    pub revision: Revision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstitutionKind {
    Tradition,
    Guild,
    Civic,
    Academy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstitutionRecord {
    pub entity: EntityId,
    pub colony: ColonyId,
    pub name: String,
    pub kind: InstitutionKind,
    pub doctrine_def: Option<String>,
    pub members: Vec<(EntityId, String)>,
    pub goals: Vec<String>,
    pub practice_hour: u8,
    pub room: Option<RoomId>,
    pub revision: Revision,
}

/// Witness-scoped authoritative social fact queued for bounded per-tick delivery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactEvent {
    pub id: EventId,
    pub tick: u64,
    pub source: EntityId,
    pub kind_def: String,
    pub participants: Vec<EntityId>,
    pub target: Option<EntityId>,
    pub location: Option<Coord>,
    pub perception_radius: u16,
    pub institution_notice: Option<EntityId>,
    pub appraisal_hint: i16,
}
