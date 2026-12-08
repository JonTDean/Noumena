//! Base game v0.7 Many-worlds rule: Gate research/construction, word discovery, world opening,
//! inter-world travel, and background-tier simulation.

mod background;
mod io;

use background::{
    apply_travel, compute_world_hash, derive_world_from_words, step_background_world,
};
use io::{WorldAtlasMeta, WorldsCatalog, commit_worlds, drain_commands, load_meta, load_worlds};
use noumena_mod_sdk::{
    Chunk, Host, HostResult, PlanHost,
    schema::worlds::{BackgroundWorldRecord, GateState, WorldCommand},
};

const RESEARCH_REQUIRED: u16 = 100;
const BUILD_STONE_REQUIRED: u32 = 100;
const BUILD_ORE_REQUIRED: u32 = 40;
const MAX_WORLDS: usize = 32;

/// Zero-overhead footprint plan: world atlas state lives in opaque components without terrain locks.
pub fn plan_worlds(_host: &dyn PlanHost) -> HostResult<Vec<Chunk>> {
    Ok(Vec::new())
}

pub fn run_worlds(host: &mut dyn Host) -> HostResult<()> {
    let Some(cat) = WorldsCatalog::discover(host)? else {
        return Ok(());
    };
    let ctx = host.context()?;
    let tick = ctx.tick;
    let commands = drain_commands(host, cat.world_command_topic, tick)?;

    // Fast path: unless commands arrived, advance background worlds on a 16-tick cadence.
    if commands.is_empty() && !tick.is_multiple_of(16) {
        return Ok(());
    }
    let mut worlds = load_worlds(host, cat.bg_world)?;
    if commands.is_empty() && worlds.is_empty() {
        return Ok(());
    }

    let (meta_id, mut meta) = load_meta(host, cat.atlas_meta)?;
    let mut spawns: Vec<BackgroundWorldRecord> = Vec::new();
    let mut dirty_ids: Vec<usize> = Vec::new();
    let mut meta_dirty = meta_id.is_none();

    // Ensure the home origin world exists once the player engages with the Gate or atlas.
    if worlds.is_empty() && !commands.is_empty() {
        let mut home = BackgroundWorldRecord::home(ctx.seed);
        home.last_tick = tick;
        home.state_hash = compute_world_hash(&home);
        spawns.push(home);
    }

    for cmd in commands {
        meta_dirty = true;
        apply_command(
            cmd,
            tick,
            &mut meta,
            &mut worlds,
            &mut spawns,
            &mut dirty_ids,
        );
    }

    // Step every non-focused world through the deterministic background detail tier.
    if tick.is_multiple_of(16) {
        for (idx, (_, rec)) in worlds.iter_mut().enumerate() {
            if !rec.focused {
                step_background_world(rec, tick);
                if !dirty_ids.contains(&idx) {
                    dirty_ids.push(idx);
                }
            }
        }
        for rec in &mut spawns {
            if !rec.focused {
                step_background_world(rec, tick);
            }
        }
    }

    if !meta_dirty && dirty_ids.is_empty() && spawns.is_empty() {
        return Ok(());
    }
    let updated: Vec<_> = dirty_ids
        .into_iter()
        .map(|i| (worlds[i].0, worlds[i].1.clone()))
        .collect();
    commit_worlds(host, &cat, meta_id, &meta, &updated, &spawns)
}

fn apply_command(
    cmd: WorldCommand,
    tick: u64,
    meta: &mut WorldAtlasMeta,
    worlds: &mut [(noumena_mod_sdk::EntityId, BackgroundWorldRecord)],
    spawns: &mut Vec<BackgroundWorldRecord>,
    dirty_ids: &mut Vec<usize>,
) {
    match cmd {
        WorldCommand::ResearchGate { progress } => {
            meta.research_progress = meta
                .research_progress
                .saturating_add(progress)
                .min(RESEARCH_REQUIRED);
            if meta.research_progress >= RESEARCH_REQUIRED
                && meta.gate_state == GateState::Unresearched as u8
            {
                meta.gate_state = GateState::Researched as u8;
            }
        }
        WorldCommand::BuildGate {
            stone_spent,
            ore_spent,
        } => {
            if meta.gate_state >= GateState::Researched as u8 {
                meta.build_stone = meta.build_stone.saturating_add(stone_spent);
                meta.build_ore = meta.build_ore.saturating_add(ore_spent);
                if meta.build_stone >= BUILD_STONE_REQUIRED && meta.build_ore >= BUILD_ORE_REQUIRED
                {
                    meta.gate_state = GateState::Active as u8;
                } else if meta.gate_state < GateState::Active as u8 {
                    meta.gate_state = GateState::UnderConstruction as u8;
                }
            }
        }
        WorldCommand::DiscoverWord { word } => {
            let norm = word.trim().to_ascii_lowercase();
            if !norm.is_empty() && !meta.discovered_words.contains(&norm) {
                meta.discovered_words.push(norm);
            }
        }
        WorldCommand::OpenWorld { words } => {
            if meta.gate_state < GateState::Active as u8
                || worlds.len() + spawns.len() >= MAX_WORLDS
            {
                return;
            }
            let Some((norm_words, seed, temp, moist, ore, danger)) =
                derive_world_from_words(&words)
            else {
                return;
            };
            // Idempotent: opening the same words twice returns the existing world.
            if worlds.iter().any(|(_, w)| w.seed == seed) || spawns.iter().any(|w| w.seed == seed) {
                return;
            }
            let world_id = meta.next_world_id;
            meta.next_world_id = meta.next_world_id.saturating_add(1);
            let mut rec = BackgroundWorldRecord {
                world_id,
                seed,
                words: norm_words,
                focused: false,
                last_tick: tick,
                danger_level: danger,
                temp_offset: temp,
                moisture_offset: moist,
                ore_permille: ore,
                plant_biomass: (10_000i32 + i32::from(moist) * 35).clamp(1500, 24_000) as u32,
                animal_pop: 650,
                pawn_count: 0,
                food_stock: 0,
                wood_stock: 0,
                stone_stock: 0,
                ore_stock: 0,
                morale: 75,
                state_hash: 0,
            };
            rec.state_hash = compute_world_hash(&rec);
            spawns.push(rec);
        }
        WorldCommand::Travel(m) => {
            if meta.gate_state >= GateState::Active as u8 && m.from_world != m.to_world {
                apply_travel(&m, worlds, dirty_ids);
            }
        }
        WorldCommand::FocusWorld { world_id } => {
            if !worlds.iter().any(|(_, w)| w.world_id == world_id)
                && !spawns.iter().any(|w| w.world_id == world_id)
            {
                return;
            }
            meta.focused_world = world_id;
            for (i, (_, w)) in worlds.iter_mut().enumerate() {
                let want = w.world_id == world_id;
                if w.focused != want {
                    if want {
                        step_background_world(w, tick);
                    }
                    w.focused = want;
                    w.last_tick = tick;
                    w.state_hash = compute_world_hash(w);
                    if !dirty_ids.contains(&i) {
                        dirty_ids.push(i);
                    }
                }
            }
        }
    }
}
