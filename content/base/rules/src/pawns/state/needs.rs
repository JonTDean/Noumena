//! Deterministic pawn needs decay, mood evaluation, and peer relationship updates.

use super::{ActiveJob, PawnRecord};
use noumena_mod_sdk::{
    Coord,
    schema::{ItemKind, PawnAction},
};

pub fn tick_needs(pawn: &mut PawnRecord, tick: u64) {
    let dt = tick.saturating_sub(pawn.last_tick).min(64) as u16;
    if dt == 0 {
        return;
    }
    pawn.last_tick = tick;
    pawn.ability_cd = pawn.ability_cd.saturating_sub(dt);

    // Hunger, fatigue, comfort, focus decay gently each tick.
    pawn.needs[0] = pawn.needs[0].saturating_add(dt).min(1000);
    let fatigue_rate = if matches!(
        pawn.action,
        PawnAction::Mine | PawnAction::Build | PawnAction::Run
    ) {
        2
    } else {
        1
    };
    pawn.needs[1] = pawn.needs[1]
        .saturating_add(dt.saturating_mul(fatigue_rate))
        .min(1000);
    pawn.needs[2] = pawn.needs[2].saturating_add(dt / 2).min(1000);
    pawn.needs[3] = pawn.needs[3].saturating_add(dt / 2).min(1000);

    // Self-care when urgent and idle or explicitly resting/eating.
    if pawn.job == Some(ActiveJob::Eat) || (pawn.job.is_none() && pawn.needs[0] >= 720) {
        if pawn.inventory[ItemKind::Rations as usize] > 0 {
            pawn.inventory[ItemKind::Rations as usize] -= 1;
            pawn.needs[0] = pawn.needs[0].saturating_sub(520);
            pawn.action = PawnAction::Eat;
            pawn.job = None;
        }
    } else if pawn.job == Some(ActiveJob::Rest) || (pawn.job.is_none() && pawn.needs[1] >= 780) {
        pawn.needs[1] = pawn.needs[1].saturating_sub(dt.saturating_mul(18));
        pawn.needs[2] = pawn.needs[2].saturating_sub(dt.saturating_mul(10));
        pawn.action = PawnAction::Sleep;
        if pawn.needs[1] <= 180 {
            pawn.job = None;
            pawn.action = PawnAction::Idle;
        }
    }

    // Recompute mood from needs + average peer relationship affinity.
    let avg_need = (u32::from(pawn.needs[0])
        + u32::from(pawn.needs[1])
        + u32::from(pawn.needs[2])
        + u32::from(pawn.needs[3]))
        / 4;
    let rel_bonus: i32 = if pawn.relationships.is_empty() {
        0
    } else {
        let sum: i32 = pawn.relationships.iter().map(|&(_, s)| i32::from(s)).sum();
        (sum / pawn.relationships.len() as i32) / 10
    };
    let base = 100_i32 - (avg_need as i32 / 12) + rel_bonus + if pawn.is_hero { 4 } else { 0 };
    pawn.mood = base.clamp(5, 100) as u8;
}

/// Updates social relationship edges when peers work or rest within 4 tiles.
pub fn update_relationships(pawns: &mut [(u64, PawnRecord)], tick: u64) {
    if !tick.is_multiple_of(32) || pawns.len() < 2 {
        return;
    }
    let positions: Vec<(u64, Coord)> = pawns.iter().map(|(id, p)| (*id, p.pos)).collect();
    for (idx, (id, pawn)) in pawns.iter_mut().enumerate() {
        for &(other_id, other_pos) in positions.iter().skip(idx + 1).take(6) {
            if other_id == *id || other_pos.z != pawn.pos.z {
                continue;
            }
            let dist = (other_pos.x - pawn.pos.x).abs() + (other_pos.y - pawn.pos.y).abs();
            if dist <= 4 {
                bump_rel(&mut pawn.relationships, other_id, 2);
            }
        }
    }
}

fn bump_rel(list: &mut Vec<(u64, i8)>, peer: u64, delta: i8) {
    if let Some((_, score)) = list.iter_mut().find(|(id, _)| *id == peer) {
        *score = score.saturating_add(delta).clamp(-100, 100);
    } else if list.len() < 8 {
        list.push((peer, delta));
    }
}
