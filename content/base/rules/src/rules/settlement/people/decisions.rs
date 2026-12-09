//! Bounded memories, witness-scoped fact queue, staggered decision stepping & action selection.

use super::{MemoryData, PeopleState, QueuedFact};
use noumena_mod_sdk::{
    EntityId,
    schema::settlement::{
        MAX_DECISIONS_PER_TICK, MAX_FACT_QUEUE, MAX_FACTS_PER_TICK, MAX_PINNED_MEMORIES,
        MAX_RECENT_MEMORIES, RuleError,
        people::{ActionCandidate, Decision, DecisionContext, choose_action},
    },
};

impl PeopleState {
    /// Enqueues a witness-scoped social fact; returns `QuotaExceeded` at 65,536 (never silent drop).
    pub fn push_fact(&mut self, mut fact: QueuedFact) -> Result<u64, RuleError> {
        if self.fact_queue.len() >= MAX_FACT_QUEUE {
            return Err(RuleError::QuotaExceeded);
        }
        self.next_event_id += 1;
        fact.event_id = self.next_event_id;
        let id = fact.event_id;
        self.fact_queue.push_back(fact);
        Ok(id)
    }

    /// Appends a bounded memory (`128` recent + `32` pinned), merging low-importance repeats first.
    pub fn add_memory(&mut self, pawn_id: u64, mem: MemoryData) {
        let list = self.memories.entry(pawn_id).or_default();
        if !mem.pinned
            && mem.importance < 300
            && let Some(existing) = list.iter_mut().find(|m| {
                !m.pinned && m.kind_def == mem.kind_def && m.participants == mem.participants
            })
        {
            existing.repeat_count = existing.repeat_count.saturating_add(1);
            existing.created_tick = mem.created_tick;
            existing.expires_tick = mem.expires_tick;
            return;
        }
        list.push(mem);
        let pinned_count = list.iter().filter(|m| m.pinned).count();
        if pinned_count > MAX_PINNED_MEMORIES
            && let Some(pos) = list.iter().position(|m| m.pinned)
        {
            list.remove(pos);
        }
        let recent_count = list.iter().filter(|m| !m.pinned).count();
        if recent_count > MAX_RECENT_MEMORIES
            && let Some((idx, _)) = list
                .iter()
                .enumerate()
                .filter(|(_, m)| !m.pinned)
                .min_by_key(|(_, m)| (m.importance, m.created_tick))
        {
            list.remove(idx);
        }
    }

    /// Evaluates up to `MAX_DECISIONS_PER_TICK` staggered pawns per tick (`<= 120` ticks fairness for 1,000 pawns).
    pub fn step_decisions(&mut self, tick: u64) -> usize {
        let ids: Vec<u64> = self
            .pawns
            .values()
            .filter(|p| p.alive)
            .map(|p| p.id)
            .collect();
        if ids.is_empty() {
            return 0;
        }
        let mut evaluated = 0usize;
        let budget = MAX_DECISIONS_PER_TICK.min(ids.len());
        for _ in 0..budget {
            let idx = self.decision_cursor % ids.len();
            self.decision_cursor = self.decision_cursor.wrapping_add(1);
            let pid = ids[idx];
            if let Some(p) = self.pawns.get_mut(&pid) {
                p.last_decision_tick = tick;
                evaluated += 1;
                self.decisions_evaluated_total += 1;
            }
        }
        evaluated
    }

    /// Processes up to `MAX_FACTS_PER_TICK` queued facts strictly respecting witness/notice visibility.
    pub fn drain_facts(&mut self, tick: u64) -> usize {
        let mut count = 0usize;
        while count < MAX_FACTS_PER_TICK {
            let Some(fact) = self.fact_queue.pop_front() else {
                break;
            };
            self.apply_single_fact(&fact, tick);
            count += 1;
            self.facts_processed_total += 1;
        }
        count
    }

    /// Evaluates an explicit/autonomous decision for `pawn_id` under `contracts.md` §4 rules.
    #[must_use]
    pub fn evaluate_pawn_decision(
        &self,
        pawn_id: u64,
        tick: u64,
        max_need_urgency: i16,
        candidates: &[ActionCandidate],
    ) -> Decision {
        let Some(p) = self.pawns.get(&pawn_id) else {
            return Decision {
                selected_action: None,
                selected_target: None,
                score: 0,
                explicit_used: false,
                rejected_reason: None,
            };
        };
        let ctx = DecisionContext {
            tick,
            pawn: EntityId::new(pawn_id).expect("non-zero entity id"),
            explicit_order_id: p.explicit_order_id,
            explicit_hold: p.explicit_hold,
            max_need_urgency,
        };
        choose_action(&ctx, candidates)
    }
}
