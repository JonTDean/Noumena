//! Deterministic pawn action selection (`contracts.md` §4): explicit player orders prevail,
//! autonomous choices rank by work priority and weighted utility with stable ID tie-breaking.

use super::super::ReasonCode;
use crate::EntityId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionCandidate {
    pub action_id: u64,
    pub target_id: u64,
    pub work_category: Option<String>,
    /// `0` = disabled, `1` = highest priority, `2..=9` lower priority.
    pub priority: u8,
    pub is_self_care: bool,
    pub is_explicit_order: bool,
    pub feasible: bool,
    pub infeasible_reason: Option<ReasonCode>,
    /// `-1000..=1000`
    pub urgency: i16,
    /// `0..=1000`
    pub travel: i16,
    /// `-1000..=1000`
    pub skill: i16,
    /// `-1000..=1000`
    pub personal: i16,
    /// `-1000..=1000`
    pub group: i16,
}

impl ActionCandidate {
    /// Weighted autonomous score: `4*urgency + 2*skill + personal + group - 2*travel`.
    #[must_use]
    pub const fn score(&self) -> i32 {
        4 * (self.urgency as i32)
            + 2 * (self.skill as i32)
            + (self.personal as i32)
            + (self.group as i32)
            - 2 * (self.travel as i32)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionContext {
    pub tick: u64,
    pub pawn: EntityId,
    pub explicit_order_id: Option<u64>,
    pub explicit_hold: bool,
    pub max_need_urgency: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub selected_action: Option<u64>,
    pub selected_target: Option<u64>,
    pub score: i32,
    pub explicit_used: bool,
    pub rejected_reason: Option<ReasonCode>,
}

/// Evaluates candidates under `contracts.md` §4 rules:
/// 1. Explicit Hold survives autonomous evaluation until canceled or incapacitated.
/// 2. Explicit order is evaluated BEFORE any personality/score comparison; if infeasible, return
///    its typed failure without fabricating an autonomous replacement.
/// 3. Need urgency `>= 900` schedules feasible self-care before autonomous work.
/// 4. Autonomous work compares enabled priority (`1` highest), then `score()`, then stable IDs.
#[must_use]
pub fn choose_action(ctx: &DecisionContext, candidates: &[ActionCandidate]) -> Decision {
    if ctx.explicit_hold {
        return Decision {
            selected_action: None,
            selected_target: None,
            score: 0,
            explicit_used: true,
            rejected_reason: None,
        };
    }
    if let Some(order_id) = ctx.explicit_order_id {
        if let Some(c) = candidates
            .iter()
            .find(|c| c.is_explicit_order && c.action_id == order_id)
        {
            return if c.feasible {
                Decision {
                    selected_action: Some(c.action_id),
                    selected_target: Some(c.target_id),
                    score: c.score(),
                    explicit_used: true,
                    rejected_reason: None,
                }
            } else {
                Decision {
                    selected_action: None,
                    selected_target: None,
                    score: 0,
                    explicit_used: true,
                    rejected_reason: c
                        .infeasible_reason
                        .clone()
                        .or_else(|| Some(ReasonCode::new("noumena.base:order_infeasible"))),
                }
            };
        }
        return Decision {
            selected_action: None,
            selected_target: None,
            score: 0,
            explicit_used: true,
            rejected_reason: Some(ReasonCode::new("noumena.base:order_not_found")),
        };
    }

    let urgent_care =
        ctx.max_need_urgency >= 900 && candidates.iter().any(|c| c.feasible && c.is_self_care);

    let mut best: Option<&ActionCandidate> = None;
    for c in candidates {
        if !c.feasible {
            continue;
        }
        if c.work_category.is_some() && c.priority == 0 {
            continue;
        }
        if urgent_care && !c.is_self_care {
            continue;
        }
        let better = match best {
            None => true,
            Some(prev) => rank_key(c) > rank_key(prev),
        };
        if better {
            best = Some(c);
        }
    }

    match best {
        Some(c) => Decision {
            selected_action: Some(c.action_id),
            selected_target: Some(c.target_id),
            score: c.score(),
            explicit_used: false,
            rejected_reason: None,
        },
        None => Decision {
            selected_action: None,
            selected_target: None,
            score: 0,
            explicit_used: false,
            rejected_reason: candidates.iter().find_map(|c| c.infeasible_reason.clone()),
        },
    }
}

/// Higher tuple wins: self-care priority (when urgent), lower numeric priority (`1` > `2`), higher
/// score, then lower stable `(action_id, target_id)` for deterministic tie-break.
fn rank_key(c: &ActionCandidate) -> (u8, i32, u64, u64) {
    let prio_rank = match (c.work_category.is_some(), c.priority) {
        (true, p) if p > 0 => u8::MAX.saturating_sub(p),
        _ => 1,
    };
    (
        prio_rank,
        c.score(),
        u64::MAX - c.action_id,
        u64::MAX - c.target_id,
    )
}
