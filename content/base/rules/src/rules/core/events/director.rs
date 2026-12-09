//! Noumena's original continuous-pressure Event Director ("The Weaver").
//!
//! Unlike discrete storyteller archetypes, The Weaver tracks two continuous pressure axes —
//! ecological stress (`eco_pressure`) and colonial expansion (`colony_pressure`) — balanced
//! by automatic relief valleys (`relief_ticks`) whenever concurrent hazard load spikes.

use super::{EventsCatalog, MAX_CONCURRENT_EVENTS};
use crate::pawns::state::PawnRecord;
use noumena_mod_sdk::{
    Bounds, Coord, EntityId, Host, HostResult, Query,
    abi::{Command, MAX_RECORDS, Records},
    schema::{ActiveEventRecord, DirectorState, EventCause, EventKind},
};

pub(super) fn step_director(
    tick: u64,
    seed: u64,
    extent: Bounds,
    events: &[(EntityId, ActiveEventRecord)],
    spawns: &mut Vec<ActiveEventRecord>,
    dir: &mut DirectorState,
) {
    dir.last_eval_tick = tick;
    let active_hazards = events
        .iter()
        .filter(|(_, e)| {
            matches!(
                e.kind,
                EventKind::Drought
                    | EventKind::Wildfire
                    | EventKind::Plague
                    | EventKind::Blight
                    | EventKind::FoodShortage
            )
        })
        .count() as u16;

    if dir.relief_ticks > 0 {
        dir.relief_ticks = dir.relief_ticks.saturating_sub(32);
        dir.tension = dir.tension.saturating_sub(25);
        return;
    }

    if active_hazards >= 3 {
        // Enter a relief valley and summon a restorative rainstorm if fire/drought dominates.
        dir.relief_ticks = 192;
        dir.tension = dir.tension.saturating_sub(120);
        let needs_rain = events
            .iter()
            .any(|(_, e)| matches!(e.kind, EventKind::Wildfire | EventKind::Drought))
            && !events.iter().any(|(_, e)| e.kind == EventKind::Rainstorm);
        if needs_rain && events.len() + spawns.len() < MAX_CONCURRENT_EVENTS {
            let center = events
                .iter()
                .find(|(_, e)| matches!(e.kind, EventKind::Wildfire | EventKind::Drought))
                .map_or(center_of(extent), |(_, e)| e.center);
            spawns.push(ActiveEventRecord {
                kind: EventKind::Rainstorm,
                cause: EventCause::Director,
                center,
                radius: 20,
                intensity: 4,
                remaining_ticks: 128,
                custom_tag: 0,
                started_tick: tick,
            });
            dir.total_triggered = dir.total_triggered.saturating_add(1);
        }
        return;
    }

    // Build continuous dual-axis pressure during calm stretches.
    dir.eco_pressure = dir.eco_pressure.saturating_add(18).min(1000);
    dir.colony_pressure = dir.colony_pressure.saturating_add(14).min(1000);
    dir.tension = dir
        .tension
        .saturating_add(24 + (dir.eco_pressure + dir.colony_pressure) / 40)
        .min(1000);

    if dir.tension < 260 || events.len() + spawns.len() >= MAX_CONCURRENT_EVENTS {
        return;
    }

    let mix = seed
        .wrapping_mul(0x517C_C1B7_2722_0A95)
        .wrapping_add(tick.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let kind = match (mix >> 8) % 5 {
        0 => EventKind::Drought,
        1 => EventKind::Rainstorm,
        2 => EventKind::Heatwave,
        3 => EventKind::Blight,
        _ => EventKind::ColdSnap,
    };
    let span_x = (extent.max.x - extent.min.x).max(1);
    let span_y = (extent.max.y - extent.min.y).max(1);
    let center = Coord {
        x: extent.min.x + ((mix as i32).abs() % span_x),
        y: extent.min.y + (((mix >> 16) as i32).abs() % span_y),
        z: (extent.min.z + extent.max.z) / 2,
    };
    spawns.push(ActiveEventRecord {
        kind,
        cause: EventCause::Director,
        center,
        radius: 14,
        intensity: 3 + ((mix >> 24) % 3) as u8,
        remaining_ticks: 240,
        custom_tag: 0,
        started_tick: tick,
    });
    dir.tension = dir.tension.saturating_sub(200);
    dir.eco_pressure = dir.eco_pressure.saturating_sub(90);
    dir.total_triggered = dir.total_triggered.saturating_add(1);
}

fn center_of(extent: Bounds) -> Coord {
    Coord {
        x: (extent.min.x + extent.max.x) / 2,
        y: (extent.min.y + extent.max.y) / 2,
        z: (extent.min.z + extent.max.z) / 2,
    }
}

pub(super) fn apply_colony_effects(
    host: &mut dyn Host,
    cat: &EventsCatalog,
    events: &[(EntityId, ActiveEventRecord)],
) -> HostResult<()> {
    let has_food = events
        .iter()
        .any(|(_, e)| e.kind == EventKind::FoodShortage);
    let has_plague = events.iter().any(|(_, e)| e.kind == EventKind::Plague);
    let has_fire = events.iter().any(|(_, e)| e.kind == EventKind::Wildfire);
    if !has_food && !has_plague && !has_fire {
        return Ok(());
    }
    let batch = host.query(Query {
        component: cat.pawn,
        after: EntityId::START,
        limit: 64,
        due: None,
        bounds: None,
    })?;
    let mut dirty: Vec<(EntityId, Vec<u8>)> = Vec::new();
    for rec in Records::decode(&batch.bytes)?.iter() {
        let Ok(mut pawn) = PawnRecord::decode(rec.payload) else {
            continue;
        };
        let mut changed = false;
        if has_food {
            pawn.needs[0] = pawn.needs[0].saturating_add(25).min(1000);
            pawn.mood = pawn.mood.saturating_sub(2).max(10);
            changed = true;
        }
        if has_plague {
            pawn.needs[1] = pawn.needs[1].saturating_add(20).min(1000);
            pawn.health = pawn.health.saturating_sub(1).max(20);
            changed = true;
        }
        if has_fire
            && events.iter().any(|(_, e)| {
                e.kind == EventKind::Wildfire
                    && (e.center.x - pawn.pos.x).abs() <= i32::from(e.radius)
                    && (e.center.y - pawn.pos.y).abs() <= i32::from(e.radius)
            })
        {
            pawn.mood = pawn.mood.saturating_sub(3).max(10);
            changed = true;
        }
        if changed {
            dirty.push((rec.entity, pawn.encode()));
        }
    }
    if !dirty.is_empty() {
        let cmds: Vec<Command<'_>> = dirty
            .iter()
            .take(MAX_RECORDS)
            .map(|(entity, payload)| Command::Put {
                entity: *entity,
                component: cat.pawn,
                payload,
            })
            .collect();
        let _ = host.submit(&cmds)?;
    }
    Ok(())
}
