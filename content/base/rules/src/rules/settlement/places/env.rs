//! Room environmental habitability (`T16`): tenths °C temperature, insulation & open-door
//! mixing, daylight/fixture light, machinery noise falloff, and comfort scoring.

use super::rooms::{CellKind, RoomIndex};
use noumena_mod_sdk::schema::settlement::places::{BuildingRecord, assess_room};
use std::collections::BTreeMap;

/// Recomputes room temperature, light, noise, and comfort using an order-independent snapshot
/// (`contracts.md` §5). Runs every 60 ticks (never when paused).
pub fn step_environment(
    index: &mut RoomIndex,
    buildings: &[BuildingRecord],
    exterior_temp_tenths_c: i16,
) {
    if index.rooms.is_empty() {
        return;
    }
    let snapshot_temp: BTreeMap<u64, i16> = index
        .rooms
        .iter()
        .map(|(&id, r)| (id, r.temp_tenths_c))
        .collect();

    // Pre-index open-door adjacent room pairs for order-independent temperature mixing.
    let mut adj_rooms: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (&coord, &kind) in &index.cells {
        if matches!(kind, CellKind::Door { open: true }) {
            let mut touching = Vec::new();
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(&rid) = index
                    .tile_to_room
                    .get(&(coord.0 + dx, coord.1 + dy, coord.2))
                    && !touching.contains(&rid)
                {
                    touching.push(rid);
                }
            }
            if touching.len() >= 2 {
                let (a, b) = (touching[0], touching[1]);
                adj_rooms.entry(a).or_default().push(b);
                adj_rooms.entry(b).or_default().push(a);
            }
        }
    }

    // Active building contributions per room + cross-room machinery noise falloff (radius 10).
    let mut heat_by_room: BTreeMap<u64, i32> = BTreeMap::new();
    let mut light_by_room: BTreeMap<u64, u16> = BTreeMap::new();
    let mut noise_sources: Vec<((i32, i32, i32), u16)> = Vec::new();
    for b in buildings {
        if !b.active || b.condition == 0 {
            continue;
        }
        let pos = (b.anchor.x, b.anchor.y, b.anchor.z);
        if let Some(&rid) = index.tile_to_room.get(&pos) {
            *heat_by_room.entry(rid).or_default() += i32::from(b.heat_tenths_c);
            let cur_l = light_by_room.entry(rid).or_default();
            *cur_l = (*cur_l).max(b.light_level);
        }
        if b.noise_level > 0 {
            noise_sources.push((pos, b.noise_level));
        }
    }

    let rids: Vec<u64> = index.rooms.keys().copied().collect();
    for rid in rids {
        let Some(room) = index.rooms.get_mut(&rid) else {
            continue;
        };
        let cur_t = i32::from(snapshot_temp[&rid]);
        // Sheltered rooms insulate (1/8 approach toward exterior); unroofed equilibrate faster (1/2).
        let divisor = if room.sheltered { 8 } else { 2 };
        let mut next_t = cur_t + (i32::from(exterior_temp_tenths_c) - cur_t) / divisor;
        next_t += heat_by_room.get(&rid).copied().unwrap_or(0);
        if let Some(neighbors) = adj_rooms.get(&rid) {
            for &nid in neighbors {
                if let Some(&nt) = snapshot_temp.get(&nid) {
                    next_t += (i32::from(nt) - cur_t) / 4;
                }
            }
        }
        room.temp_tenths_c = next_t.clamp(-400, 800) as i16;

        let daylight = if room.sheltered { 200u16 } else { 1000u16 };
        room.light = daylight
            .max(light_by_room.get(&rid).copied().unwrap_or(0))
            .min(1000);

        let center = room.tiles.first().copied().unwrap_or((0, 0, room.level));
        let mut total_noise = 0u32;
        for &(src, level) in &noise_sources {
            if src.2 != center.2 {
                continue;
            }
            let dist = ((src.0 - center.0).abs() + (src.1 - center.1).abs()) as u32;
            if dist <= 12 {
                let contrib = u32::from(level) * (13 - dist) / 13;
                total_noise = total_noise.saturating_add(contrib);
            }
        }
        room.noise = total_noise.min(1000) as u16;
        let sdk_room = room.to_sdk();
        room.comfort = assess_room(&sdk_room, &[], &[]).comfort;
    }
}
