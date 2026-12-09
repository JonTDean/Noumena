//! Deterministic spatial-hashed combat engine for 100-attacker raids on 1,000-pawn colonies.

use super::io::{FactionsWorldState, StoredUnit};
use noumena_mod_sdk::{
    Coord,
    schema::factions::{CombatUnitRecord, RaidSummary},
};
use std::collections::BTreeMap;

const CELL_SHIFT: i32 = 3; // 8x8 tile spatial hash cells.

fn mix64(seed: u64, tick: u64, unit_id: u64) -> u64 {
    let mut x = seed
        ^ tick.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ unit_id.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

pub fn dispatch_raid(
    state: &mut FactionsWorldState,
    raider_faction: u32,
    target_faction: u32,
    attackers: u16,
    origin: Coord,
    tick: u64,
) {
    let count = attackers.clamp(1, 200);
    let raid_id = state.next_raid_id;
    state.next_raid_id = state.next_raid_id.saturating_add(1);
    let mut defenders_present = state
        .units
        .iter()
        .filter(|u| !u.is_attacker && u.hp > 0 && u.faction_id == target_faction)
        .count() as u16;
    let needed_defenders = count.saturating_sub(defenders_present).min(120);
    for i in 0..needed_defenders {
        let uid = state.next_unit_id;
        state.next_unit_id += 1;
        state.units.push(StoredUnit::from_record(CombatUnitRecord {
            id: uid,
            faction_id: target_faction,
            is_attacker: false,
            pos: Coord {
                x: origin.x + (i as i32 % 12) - 6,
                y: origin.y + (i as i32 / 12) - 4,
                z: origin.z,
            },
            hp: 100,
            max_hp: 100,
            attack: 16,
            armor: 6,
            morale: 90,
            retreating: false,
        }));
    }
    defenders_present = defenders_present.saturating_add(needed_defenders);
    for i in 0..count {
        let uid = state.next_unit_id;
        state.next_unit_id += 1;
        state.units.push(StoredUnit::from_record(CombatUnitRecord {
            id: uid,
            faction_id: raider_faction,
            is_attacker: true,
            pos: Coord {
                x: origin.x + (i as i32 % 10) - 5,
                y: origin.y + 10 + (i as i32 / 10),
                z: origin.z,
            },
            hp: 85,
            max_hp: 85,
            attack: 14,
            armor: 4,
            morale: 80,
            retreating: false,
        }));
    }
    let mut raids = state.decoded_raids();
    raids.push(RaidSummary {
        id: raid_id,
        raider_faction,
        target_faction,
        started_tick: tick,
        attackers_initial: count,
        attackers_alive: count,
        defenders_alive: defenders_present,
        casualties_attackers: 0,
        casualties_defenders: 0,
        active: true,
        outcome: 0,
    });
    state.set_raids(&raids);
    state.rally_point = Some([origin.x, origin.y, origin.z]);
}

pub fn step_combat(state: &mut FactionsWorldState, seed: u64, tick: u64) -> bool {
    if state.units.is_empty() {
        return false;
    }
    let rally = state.rally_point.unwrap_or([32, 32, 16]);
    let mut cells: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
    for (idx, u) in state.units.iter().enumerate() {
        if u.hp > 0 {
            cells
                .entry((u.pos[0] >> CELL_SHIFT, u.pos[1] >> CELL_SHIFT))
                .or_default()
                .push(idx);
        }
    }

    let n = state.units.len();
    let mut dmg: Vec<(usize, u16)> = Vec::new();
    for i in 0..n {
        let u = state.units[i].clone();
        if u.hp == 0 {
            continue;
        }
        if u.retreating {
            state.units[i].pos[1] += if u.is_attacker { 1 } else { -1 };
            continue;
        }
        let cx = u.pos[0] >> CELL_SHIFT;
        let cy = u.pos[1] >> CELL_SHIFT;
        let mut best: Option<(i32, usize)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &j in cells.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let o = &state.units[j];
                    if o.hp > 0 && o.is_attacker != u.is_attacker {
                        let d = (o.pos[0] - u.pos[0]).abs() + (o.pos[1] - u.pos[1]).abs();
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, j));
                        }
                    }
                }
            }
        }
        if let Some((dist, target_idx)) = best {
            if dist <= 2 {
                let roll = (mix64(seed, tick, u.id) % 5) as u16;
                let armor = state.units[target_idx].armor;
                let hit = u.attack.saturating_add(roll).saturating_sub(armor).max(2);
                dmg.push((target_idx, hit));
            } else {
                let tp = state.units[target_idx].pos;
                state.units[i].pos[0] += (tp[0] - u.pos[0]).signum();
                state.units[i].pos[1] += (tp[1] - u.pos[1]).signum();
            }
        } else {
            state.units[i].pos[0] += (rally[0] - u.pos[0]).signum();
            state.units[i].pos[1] += (rally[1] - u.pos[1]).signum();
        }
    }

    let (mut atk_ko, mut def_ko) = (0u16, 0u16);
    for (idx, hit) in dmg {
        let u = &mut state.units[idx];
        if u.hp == 0 {
            continue;
        }
        u.hp = u.hp.saturating_sub(hit);
        u.morale = u.morale.saturating_sub((hit / 3).min(12) as u8);
        if u.hp == 0 {
            if u.is_attacker {
                atk_ko += 1;
            } else {
                def_ko += 1;
            }
        } else if u.morale < 20 {
            u.retreating = true;
        }
    }

    let (mut attackers_alive, mut defenders_alive) = (0u16, 0u16);
    for u in &state.units {
        if u.hp > 0 && u.is_attacker && !u.retreating {
            attackers_alive += 1;
        } else if u.hp > 0 && !u.is_attacker {
            defenders_alive += 1;
        }
    }
    let mut raids = state.decoded_raids();
    for r in raids.iter_mut().filter(|r| r.active) {
        r.attackers_alive = attackers_alive;
        r.defenders_alive = defenders_alive;
        r.casualties_attackers = r.casualties_attackers.saturating_add(atk_ko);
        r.casualties_defenders = r.casualties_defenders.saturating_add(def_ko);
        if attackers_alive == 0 {
            r.active = false;
            r.outcome = 1;
        } else if defenders_alive == 0 {
            r.active = false;
            r.outcome = 2;
        }
    }
    let any_active = raids.iter().any(|r| r.active);
    state.set_raids(&raids);
    if any_active {
        state.units.retain(|u| u.hp > 0);
    } else {
        state.units.clear();
    }
    true
}
