//! Witness-scoped fact propagation, belief appraisal, and bounded social edge pruning.

use super::super::{MemoryData, PeopleState, QueuedFact};
use super::EdgeData;
use noumena_mod_sdk::schema::settlement::{
    CONVERSATION_COOLDOWN_TICKS, MAX_EDGES_PER_PAWN, TICKS_PER_DAY,
};
use std::collections::BTreeSet;

impl PeopleState {
    /// Applies one witness-scoped fact (`contracts.md` §4 & §11): participants and nearby witnesses
    /// (or explicit institution members) observe it; never global omniscient propagation.
    pub(in crate::rules::settlement::people) fn apply_single_fact(
        &mut self,
        fact: &QueuedFact,
        tick: u64,
    ) {
        let mut observers: BTreeSet<u64> = fact.participants.iter().copied().collect();
        if let Some(loc) = fact.location
            && fact.perception_radius > 0
        {
            let r = i32::from(fact.perception_radius);
            for (&pid, p) in &self.pawns {
                if p.alive
                    && p.position[2] == loc[2]
                    && (p.position[0] - loc[0]).abs() + (p.position[1] - loc[1]).abs() <= r
                {
                    observers.insert(pid);
                }
            }
        }
        if let Some(inst_id) = fact.institution_notice
            && let Some(inst) = self.institutions.get(&inst_id)
        {
            for &(pid, _) in &inst.members {
                observers.insert(pid);
            }
        }
        for obs in observers {
            let appraisal = self.appraise_fact(obs, fact);
            let major = fact.kind_def.contains("conflict") || fact.kind_def.contains("partnership");
            let ttl = if major {
                30 * TICKS_PER_DAY
            } else {
                3 * TICKS_PER_DAY
            };
            self.add_memory(
                obs,
                MemoryData {
                    event_id: fact.event_id,
                    kind_def: fact.kind_def.clone(),
                    appraisal,
                    importance: if major { 650 } else { 250 },
                    pinned: fact.kind_def.contains("partnership"),
                    created_tick: tick,
                    expires_tick: Some(tick + ttl),
                    participants: fact.participants.clone(),
                    repeat_count: 1,
                },
            );
        }
        // Apply pairwise directed social effects with 3,600-tick cooldown (`contracts.md` §11).
        let (da, dt, dr, dob) = match fact.kind_def.as_str() {
            "noumena.base:shared_meal" => (100i16, 75i16, 0i16, 0i16),
            "noumena.base:conversation" => (40, 25, 0, 0),
            "noumena.base:shared_work" => (0, 20, 40, 0),
            "noumena.base:care_received" => (75, 100, 0, 50),
            _ => (0, 0, 0, 0),
        };
        if (da, dt, dr, dob) != (0, 0, 0, 0) && fact.participants.len() >= 2 {
            let mut sorted = fact.participants.clone();
            sorted.sort_unstable();
            sorted.dedup();
            for &a in &sorted {
                for &b in &sorted {
                    if a == b {
                        continue;
                    }
                    let app = self.appraise_fact(a, fact);
                    let eff_aff = if app < 0 { -da } else { da };
                    let edge = self.edges.entry((a, b)).or_insert_with(|| EdgeData {
                        from: a,
                        to: b,
                        ..Default::default()
                    });
                    if edge.distinct_episodes > 0
                        && tick.saturating_sub(edge.last_interaction_tick)
                            < CONVERSATION_COOLDOWN_TICKS
                    {
                        continue;
                    }
                    edge.affection = (edge.affection + eff_aff).clamp(-1000, 1000);
                    edge.trust = (edge.trust + dt).clamp(-1000, 1000);
                    edge.respect = (edge.respect + dr).clamp(-1000, 1000);
                    edge.obligation = (edge.obligation + dob).clamp(-1000, 1000);
                    edge.distinct_episodes += 1;
                    edge.last_interaction_tick = tick;
                    edge.importance = edge.importance.max(200);
                }
                self.prune_edges_for(a);
            }
        }
    }

    fn appraise_fact(&self, pawn: u64, fact: &QueuedFact) -> i16 {
        let mut score = fact.appraisal_hint;
        if let Some(b) = self.beliefs.get(&pawn) {
            for (k, w) in &b.value_weights {
                if fact.kind_def.contains(k.as_str()) {
                    score = (score + *w).clamp(-1000, 1000);
                }
            }
        }
        score
    }

    /// Enforces `MAX_EDGES_PER_PAWN` (64) without ever deleting durable kinship/partnership links.
    pub fn prune_edges_for(&mut self, owner: u64) {
        let mut owned: Vec<((u64, u64), u16, u64)> = self
            .edges
            .iter()
            .filter(|((f, _), _)| *f == owner)
            .map(|(&k, e)| (k, e.importance, e.last_interaction_tick))
            .collect();
        if owned.len() <= MAX_EDGES_PER_PAWN {
            return;
        }
        owned.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| b.2.cmp(&a.2))
                .then_with(|| a.0.1.cmp(&b.0.1))
        });
        for &(key, _, _) in &owned[MAX_EDGES_PER_PAWN..] {
            if let Some(evicted) = self.edges.remove(&key) {
                for kin in &mut self.kinships {
                    if (kin.a == key.0 && kin.b == key.1) || (kin.a == key.1 && kin.b == key.0) {
                        kin.saved_affection = evicted.affection;
                        kin.saved_trust = evicted.trust;
                    }
                }
            }
        }
    }
}
