//! Emergent event interaction chains and cross-domain colony/ecology effects.

use super::MAX_CONCURRENT_EVENTS;
use noumena_mod_sdk::{
    Coord, EntityId,
    schema::{ActiveEventRecord, DirectorState, EventCause, EventKind},
};

#[allow(clippy::too_many_arguments)]
fn push_chain(
    spawns: &mut Vec<ActiveEventRecord>,
    dir: &mut DirectorState,
    kind: EventKind,
    cause: EventCause,
    center: Coord,
    radius: u16,
    intensity: u8,
    remaining_ticks: u32,
    started_tick: u64,
) {
    spawns.push(ActiveEventRecord {
        kind,
        cause,
        center,
        radius,
        intensity,
        remaining_ticks,
        custom_tag: 0,
        started_tick,
    });
    dir.chain_count = dir.chain_count.saturating_add(1);
}

fn overlaps(a: &ActiveEventRecord, b: &ActiveEventRecord) -> bool {
    let reach = i32::from(a.radius) + i32::from(b.radius);
    (a.center.x - b.center.x).abs() <= reach && (a.center.y - b.center.y).abs() <= reach
}

fn has_nearby(
    events: &[(EntityId, ActiveEventRecord)],
    spawns: &[ActiveEventRecord],
    kind: EventKind,
    center: Coord,
    dist: i32,
) -> bool {
    let near = |ev: &ActiveEventRecord| {
        ev.kind == kind
            && (ev.center.x - center.x).abs() <= dist
            && (ev.center.y - center.y).abs() <= dist
    };
    events.iter().any(|(_, e)| near(e)) || spawns.iter().any(near)
}

/// Evaluates emergent cross-event chains deterministically from live world state:
/// - Severe `Drought` ignites `Wildfire` when dry duration & intensity cross threshold.
/// - `Wildfire` spreads and drives wildlife outward (`AnimalMigration`).
/// - `AnimalMigration` + burnt forage triggers `FoodShortage`.
/// - `Rainstorm` actively quenches overlapping `Wildfire` and dampens `Drought`.
/// - `Plague` and `Blight` can seed localized secondary outbreaks when intense.
#[allow(clippy::too_many_arguments)]
pub(super) fn step_emergent_chains(
    tick: u64,
    seed: u64,
    events: &mut Vec<(EntityId, ActiveEventRecord)>,
    spawns: &mut Vec<ActiveEventRecord>,
    despawns: &mut Vec<EntityId>,
    updated: &mut Vec<(EntityId, ActiveEventRecord)>,
    dir: &mut DirectorState,
) {
    let rains: Vec<ActiveEventRecord> = events
        .iter()
        .filter(|(_, e)| e.kind == EventKind::Rainstorm)
        .map(|(_, e)| *e)
        .collect();

    // 1. Rainstorms quench wildfires and dampen droughts.
    if !rains.is_empty() {
        for (id, ev) in events.iter_mut() {
            if !rains.iter().any(|r| overlaps(r, ev)) {
                continue;
            }
            if ev.kind == EventKind::Wildfire {
                ev.intensity = ev.intensity.saturating_sub(3);
                if ev.intensity == 0 {
                    despawns.push(*id);
                } else {
                    updated.push((*id, *ev));
                }
            } else if ev.kind == EventKind::Drought {
                ev.remaining_ticks = ev.remaining_ticks.saturating_sub(32);
                updated.push((*id, *ev));
            }
        }
        if !despawns.is_empty() {
            events.retain(|(id, _)| !despawns.contains(id));
        }
    }

    // 2. Emergent consequence triggers (capped per tick so chains stay bounded & O(events)).
    let snapshot: Vec<ActiveEventRecord> = events.iter().map(|(_, e)| *e).collect();
    let mut spawned_here = 0usize;
    for ev in &snapshot {
        if events.len() + spawns.len() >= MAX_CONCURRENT_EVENTS || spawned_here >= 4 {
            break;
        }
        let age = tick.saturating_sub(ev.started_tick);
        let h = seed ^ tick.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (ev.center.x as u64);
        match ev.kind {
            EventKind::Drought
                if ev.intensity >= 3
                    && age >= 16
                    && !has_nearby(events, spawns, EventKind::Wildfire, ev.center, 24) =>
            {
                let pos = Coord {
                    x: ev.center.x + ((h & 3) as i32) - 1,
                    y: ev.center.y + (((h >> 2) & 3) as i32) - 1,
                    z: ev.center.z,
                };
                push_chain(
                    spawns,
                    dir,
                    EventKind::Wildfire,
                    EventCause::EmergentDrought,
                    pos,
                    (ev.radius / 2).max(4),
                    ev.intensity.min(8),
                    160,
                    tick,
                );
                spawned_here += 1;
            }
            EventKind::Wildfire
                if ev.intensity >= 2
                    && age >= 16
                    && !has_nearby(events, spawns, EventKind::AnimalMigration, ev.center, 32) =>
            {
                let pos = Coord {
                    x: ev.center.x + 8,
                    y: ev.center.y,
                    z: ev.center.z,
                };
                push_chain(
                    spawns,
                    dir,
                    EventKind::AnimalMigration,
                    EventCause::EmergentWildfire,
                    pos,
                    ev.radius.saturating_add(6),
                    ev.intensity,
                    180,
                    tick,
                );
                spawned_here += 1;
            }
            EventKind::AnimalMigration
                if age >= 16
                    && !has_nearby(events, spawns, EventKind::FoodShortage, ev.center, 40) =>
            {
                push_chain(
                    spawns,
                    dir,
                    EventKind::FoodShortage,
                    EventCause::EmergentMigration,
                    ev.center,
                    ev.radius.saturating_add(8),
                    ev.intensity.max(2),
                    220,
                    tick,
                );
                spawned_here += 1;
            }
            EventKind::Blight
                if ev.intensity >= 4
                    && age >= 24
                    && !has_nearby(events, spawns, EventKind::FoodShortage, ev.center, 32) =>
            {
                push_chain(
                    spawns,
                    dir,
                    EventKind::FoodShortage,
                    EventCause::EmergentContagion,
                    ev.center,
                    ev.radius,
                    ev.intensity,
                    180,
                    tick,
                );
                spawned_here += 1;
            }
            _ => {}
        }
    }
}
