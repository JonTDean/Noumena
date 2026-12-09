//! Deterministic word-trait derivation and background-tier aggregate simulation for v0.7 worlds.

use noumena_mod_sdk::schema::worlds::BackgroundWorldRecord;
use xxhash_rust::xxh3::xxh3_64;

/// Look up documented base word shifts matching `noumena_world::worldgen::words::LEXICON`.
fn word_deltas(word: &str) -> Option<(i32, i32, i32, i32)> {
    // (temp_delta, moisture_delta, ore_permille_delta, danger_delta)
    Some(match word {
        "ember" => (16, -45, 150, 2),
        "frost" => (-18, 10, 50, 2),
        "hearth" => (5, 15, 0, -1),
        "cinder" => (14, -55, 250, 3),
        "rime" => (-15, -10, 100, 2),
        "solstice" => (10, -20, 0, 0),
        "spire" => (-6, -10, 300, 2),
        "hollow" => (0, 20, 200, 1),
        "basin" => (2, 35, 50, 0),
        "ridge" => (-4, -5, 250, 1),
        "archipelago" => (4, 40, 0, 1),
        "plateau" => (-2, -15, 150, 1),
        "verdant" => (2, 65, -50, -1),
        "mire" => (3, 75, -100, 2),
        "oasis" => (11, 15, 0, 0),
        "salt" => (8, -60, 100, 1),
        "mist" => (-2, 55, 0, 1),
        "monsoon" => (6, 80, 0, 2),
        "iron" => (-1, -5, 550, 1),
        "copper" => (1, 0, 450, 0),
        "quartz" => (-2, -10, 400, 0),
        "timber" => (0, 50, -50, -1),
        "lichen" => (-8, 25, 100, 0),
        "coal" => (2, -15, 500, 1),
        "abyss" => (-7, 20, 350, 4),
        "ash" => (12, -50, 250, 3),
        "gale" => (-5, 25, 50, 3),
        "quiet" => (0, 15, -50, -3),
        "echo" => (-3, 10, 200, 2),
        "lantern" => (4, 10, 150, -2),
        "threshold" => (0, 5, 300, 1),
        "aether" => (-4, 30, 350, 2),
        _ => return None,
    })
}

/// Deterministic seed and trait profile matching `noumena_world::world_from_words`.
pub fn derive_world_from_words(raw: &[String]) -> Option<(Vec<String>, u64, i8, i16, u16, u8)> {
    if raw.is_empty() || raw.len() > 10 {
        return None;
    }
    let mut words = Vec::with_capacity(raw.len());
    let mut buf = Vec::from(*b"NOUMENA-WORDS-V1");
    let (mut temp, mut moist, mut ore, mut danger) = (0i32, 0i32, 1000i32, 3i32);
    for w in raw {
        let norm = w.trim().to_ascii_lowercase();
        if norm.is_empty() {
            return None;
        }
        buf.extend_from_slice(&(norm.len() as u32).to_le_bytes());
        buf.extend_from_slice(norm.as_bytes());
        if let Some((dt, dm, dore, dd)) = word_deltas(&norm) {
            temp += dt;
            moist += dm;
            ore += dore;
            danger += dd;
        } else {
            let h = xxh3_64(norm.as_bytes());
            temp += ((h & 0x0F) as i32) - 8;
            moist += (((h >> 8) & 0x3F) as i32) - 32;
            ore += ((((h >> 24) & 0x0F) as i32) - 8) * 20;
            danger += (((h >> 32) & 0x03) as i32) - 1;
        }
        words.push(norm);
    }
    Some((
        words,
        xxh3_64(&buf),
        temp.clamp(-35, 35) as i8,
        moist.clamp(-140, 140) as i16,
        ore.clamp(400, 2500) as u16,
        danger.clamp(0, 10) as u8,
    ))
}

/// Deterministic hash of a world's aggregate state for save/resume verification.
#[must_use]
pub fn compute_world_hash(rec: &BackgroundWorldRecord) -> u64 {
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(&rec.world_id.to_le_bytes());
    buf.extend_from_slice(&rec.seed.to_le_bytes());
    buf.extend_from_slice(&rec.last_tick.to_le_bytes());
    for v in [
        rec.plant_biomass,
        rec.animal_pop,
        rec.pawn_count,
        rec.food_stock,
        rec.wood_stock,
        rec.stone_stock,
        rec.ore_stock,
    ] {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    buf.push(rec.morale);
    xxh3_64(&buf)
}

/// Advances one non-focused world through Noumena's **background** detail tier:
/// - Plants: logistic biomass growth modulated by climate/moisture.
/// - Animals: grazing carrying capacity coupled to plant biomass.
/// - Pawns/Colony: deterministic food, wood, stone & ore production minus food consumption,
///   morale adjustment, and danger-scaled wear.
pub fn step_background_world(rec: &mut BackgroundWorldRecord, tick: u64) {
    let dt = tick.saturating_sub(rec.last_tick);
    if dt == 0 {
        return;
    }
    let steps = (dt / 16).clamp(1, 64) as u32;
    let climate_bonus = (100i32 + i32::from(rec.moisture_offset) / 3
        - (i32::from(rec.temp_offset) - 4).abs() * 2)
        .clamp(35, 160) as u32;
    let plant_cap = 20_000u32.saturating_mul(climate_bonus) / 100;

    for _ in 0..steps {
        // 1. Plants degradation: logistic growth toward climate carrying capacity.
        let growth = if rec.plant_biomass < plant_cap {
            ((plant_cap - rec.plant_biomass) / 40).max(5)
        } else {
            0
        };
        let grazed = rec.animal_pop / 10;
        rec.plant_biomass = rec
            .plant_biomass
            .saturating_add(growth)
            .saturating_sub(grazed)
            .clamp(200, plant_cap.max(400));

        // 2. Animals degradation: carrying capacity coupled to plant biomass.
        let animal_cap = (rec.plant_biomass / 14).max(40);
        if rec.animal_pop < animal_cap {
            rec.animal_pop = rec
                .animal_pop
                .saturating_add(((animal_cap - rec.animal_pop) / 30).max(1));
        } else if rec.animal_pop > animal_cap {
            rec.animal_pop = rec
                .animal_pop
                .saturating_sub(((rec.animal_pop - animal_cap) / 20).max(1));
        }

        // 3. Pawns / Colony degradation: deterministic aggregate output and sustenance.
        if rec.pawn_count > 0 {
            let eff = (u32::from(rec.morale) + 40).clamp(50, 140);
            let food_prod = rec.pawn_count.saturating_mul(eff * 3) / 100 + 2;
            let food_eat = rec.pawn_count.saturating_mul(2);
            let wood_prod = (rec.pawn_count.saturating_mul(eff) / 120).max(1);
            let stone_prod = (rec.pawn_count.saturating_mul(eff) / 140).max(1);
            let ore_prod =
                (rec.pawn_count.saturating_mul(u32::from(rec.ore_permille)) / 2000).max(1);

            rec.food_stock = rec.food_stock.saturating_add(food_prod);
            if rec.food_stock >= food_eat {
                rec.food_stock -= food_eat;
                let uplift = if rec.danger_level <= 4 { 1 } else { 0 };
                rec.morale = rec.morale.saturating_add(uplift).min(95);
            } else {
                rec.food_stock = 0;
                rec.morale = rec.morale.saturating_sub(3).max(15);
            }
            rec.wood_stock = rec.wood_stock.saturating_add(wood_prod);
            rec.stone_stock = rec.stone_stock.saturating_add(stone_prod);
            rec.ore_stock = rec.ore_stock.saturating_add(ore_prod);
            if rec.danger_level >= 7 && (tick / 16).is_multiple_of(8) {
                rec.morale = rec.morale.saturating_sub(1).max(20);
            }
        }
    }
    rec.last_tick = tick;
    rec.state_hash = compute_world_hash(rec);
}

/// Transfers colonists and cargo between worlds atomically across the Gate.
pub fn apply_travel(
    m: &noumena_mod_sdk::schema::worlds::TravelManifest,
    worlds: &mut [(noumena_mod_sdk::EntityId, BackgroundWorldRecord)],
    dirty_ids: &mut Vec<usize>,
) {
    let from_idx = worlds.iter().position(|(_, w)| w.world_id == m.from_world);
    let to_idx = worlds.iter().position(|(_, w)| w.world_id == m.to_world);
    let Some(ti) = to_idx else {
        return;
    };
    let (pawns, food, wood, stone, ore) = if let Some(fi) = from_idx {
        let src = &mut worlds[fi].1;
        let pawns = m.pawns.min(src.pawn_count.max(m.pawns));
        let food = m.food.min(src.food_stock);
        let wood = m.wood.min(src.wood_stock);
        let stone = m.stone.min(src.stone_stock);
        let ore = m.ore.min(src.ore_stock);
        src.pawn_count = src.pawn_count.saturating_sub(pawns);
        src.food_stock -= food;
        src.wood_stock -= wood;
        src.stone_stock -= stone;
        src.ore_stock -= ore;
        src.state_hash = compute_world_hash(src);
        if !dirty_ids.contains(&fi) {
            dirty_ids.push(fi);
        }
        (pawns, food, wood, stone, ore)
    } else {
        (m.pawns, m.food, m.wood, m.stone, m.ore)
    };
    let dst = &mut worlds[ti].1;
    dst.pawn_count = dst.pawn_count.saturating_add(pawns);
    dst.food_stock = dst.food_stock.saturating_add(food);
    dst.wood_stock = dst.wood_stock.saturating_add(wood);
    dst.stone_stock = dst.stone_stock.saturating_add(stone);
    dst.ore_stock = dst.ore_stock.saturating_add(ore);
    dst.state_hash = compute_world_hash(dst);
    if !dirty_ids.contains(&ti) {
        dirty_ids.push(ti);
    }
}
