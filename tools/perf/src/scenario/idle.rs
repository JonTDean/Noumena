//! A subscribed default camera, warmed through the production liquid and lifecycle systems.
use std::{collections::BTreeSet, sync::mpsc, time::Instant};

use super::{PerfResult, Scenario, ScenarioError};
use bevy_ecs::prelude::{Mut, World};
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_server::{ClientMessage, ServerConfig, ServerMessage, add_protocol, build_server_app};
use noumena_sim::{TickPacing, ViewChunks};
use noumena_world::{
    ChunkStore, DEFAULT_ZOOM, LifecyclePolicy, LiquidKind, MaterialRegistry, REFERENCE_VIEWPORT,
    Shape, Tile, VIEW_LEVELS_BELOW, WorldGen, active_set, default_view_anchor, saved_view_chunks,
    view_region,
};

pub(super) fn run(scenario: &Scenario, seed: u64) -> Result<PerfResult, ScenarioError> {
    let config = ServerConfig {
        seed,
        pacing: TickPacing::Unlimited,
        ..Default::default()
    };
    let mut app = build_server_app(&config);
    let anchor = default_view_anchor(&config.world);
    let visible = saved_view_chunks(&config.world, anchor);
    let (min, max) = view_region(
        anchor.truncate().as_vec2(),
        DEFAULT_ZOOM,
        REFERENCE_VIEWPORT,
        anchor.z,
        VIEW_LEVELS_BELOW,
    );
    let (tx, commands) = mpsc::channel();
    let (replies, messages) = mpsc::channel();
    add_protocol(&mut app, commands, replies);
    app.finish();
    app.cleanup();
    tx.send(ClientMessage::ViewRegion { min, max })?;
    let active = active_set(
        &visible,
        &BTreeSet::new(),
        app.world().resource::<LifecyclePolicy>(),
        app.world().resource::<WorldGen>(),
    );
    // A sealed two-cell pocket in the generated view makes one real transfer before sleep.
    seed_water_drop(app.world_mut(), anchor);
    let initial_unsettled = app.world().resource::<ChunkStore>().unsettled().len();
    let mut slices = BTreeSet::new();
    let mut ready = false;
    for _ in 0..600 {
        app.update();
        for message in messages.try_iter() {
            match message {
                ServerMessage::ChunkSlice { coord, level, .. } => {
                    slices.insert((coord, level));
                }
                ServerMessage::CommandRejected(error) => return Err(error.into()),
                _ => {}
            }
        }
        let store = app.world().resource::<ChunkStore>();
        ready = app.world().resource::<ViewChunks>().0 == visible
            && slices.len() == visible.len() * (max.z - min.z) as usize
            && active.iter().all(|coord| store.contains(*coord))
            && store.unsettled().is_empty();
        if ready {
            break;
        }
    }
    if !ready || initial_unsettled == 0 {
        return Err("idle view failed to become resident and settle within 600 ticks".into());
    }
    let settled_depth = app
        .world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            store
                .tile(world.resource::<WorldGen>(), anchor)
                .liquid_depth()
        });
    if settled_depth != 7 {
        return Err("idle warmup failed to settle the water drop into its lower cell".into());
    }
    let start_tick = app.world().resource::<SimTick>().get();
    let started = Instant::now();
    for _ in 0..scenario.ticks {
        app.update();
        messages.try_iter().for_each(drop);
    }
    let elapsed = started.elapsed();
    let final_tick = app.world().resource::<SimTick>().get();
    let ticks = final_tick - start_tick;
    let store = app.world().resource::<ChunkStore>();
    let resident = active
        .iter()
        .filter(|coord| store.contains(**coord))
        .count();
    let unsettled = store.unsettled().len();
    if ticks != scenario.ticks || unsettled != 0 || resident != active.len() {
        return Err(format!(
            "idle measured {ticks} ticks, {resident} active chunks resident, {unsettled} unsettled"
        )
        .into());
    }
    let mut result = PerfResult::measured(scenario.name, ticks, elapsed);
    result.memory_bytes = Some(store.memory_bytes() as u64);
    result.details.extend([
        ("start_tick".into(), start_tick),
        ("final_tick".into(), final_tick),
        (
            "visible_chunks".into(),
            app.world().resource::<ViewChunks>().0.len() as u64,
        ),
        ("resident_chunks".into(), store.resident_chunks() as u64),
        ("resident_view_and_margin_chunks".into(), resident as u64),
        ("initial_unsettled_chunks".into(), initial_unsettled as u64),
        ("unsettled_chunks".into(), unsettled as u64),
        ("view_slices".into(), slices.len() as u64),
        ("settled_water_depth".into(), u64::from(settled_depth)),
    ]);
    Ok(result)
}

fn seed_water_drop(world: &mut World, bottom: IVec3) {
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let registry = world.resource::<MaterialRegistry>();
        let stone = Tile::new(
            registry.index_of("noumena.base:granite").unwrap(),
            Shape::Solid,
        );
        let air = Tile::new(registry.index_of("noumena.base:air").unwrap(), Shape::Open);
        let top = bottom + IVec3::Z;
        for centre in [bottom, top] {
            for side in [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y] {
                store.set_tile(generator, centre + side, stone);
            }
        }
        store.set_tile(generator, bottom - IVec3::Z, stone);
        store.set_tile(generator, top + IVec3::Z, stone);
        store.set_tile(generator, bottom, air);
        store.set_tile(generator, top, air.with_liquid(LiquidKind::Water, 7));
    });
}
