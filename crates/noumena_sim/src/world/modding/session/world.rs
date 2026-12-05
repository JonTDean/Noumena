use super::{ModDiagnostics, ModRuntime, ModStorage, ModWatchdog, WorldGrass};
use crate::{
    PathCache, SimSpeed, TickPacing,
    ecology::{EcologyConfig, EcologyState, RequestedView},
    tick::SimDriver,
};
use bevy_ecs::prelude::*;
use noumena_core::{SimSeed, SimTick};
use noumena_world::{ChunkStore, MaterialRegistry, WorldGen};

/// A private Bevy resource container for initializing or restoring a session. No schedules,
/// networking, callbacks, or references to the active server are installed in it.
pub fn candidate_world(
    generator: WorldGen,
    materials: MaterialRegistry,
    store: ChunkStore,
    tick: u64,
    speed: SimSpeed,
) -> World {
    let mut world = World::new();
    world.insert_resource(SimDriver::new(TickPacing::Unlimited, None));
    world.insert_resource(SimSeed(generator.seed));
    world.insert_resource(SimTick(tick));
    world.insert_resource(speed);
    world.insert_resource(generator);
    world.insert_resource(materials);
    world.insert_resource(store);
    world
}

/// Publish all validated session resources together. The production driver retains pacing
/// and exit conditions; rebinding its epoch makes the restored next tick eligible to plan.
pub fn publish_candidate(world: &mut World, mut candidate: World) {
    fn take<R: Resource>(world: &mut World, candidate: &mut World) {
        world.insert_resource(
            candidate
                .remove_resource::<R>()
                .expect("complete session candidate"),
        );
    }
    let tick = candidate.resource::<SimTick>().get();
    let seed = candidate.resource::<SimSeed>().0;
    crate::reset_clock(world, seed, tick, *candidate.resource::<SimSpeed>());
    candidate.resource_mut::<ModRuntime>().epoch = world.resource::<SimDriver>().epoch();
    take::<WorldGen>(world, &mut candidate);
    take::<MaterialRegistry>(world, &mut candidate);
    take::<ChunkStore>(world, &mut candidate);
    take::<EcologyConfig>(world, &mut candidate);
    take::<EcologyState>(world, &mut candidate);
    take::<RequestedView>(world, &mut candidate);
    take::<ModRuntime>(world, &mut candidate);
    take::<ModStorage>(world, &mut candidate);
    take::<ModDiagnostics>(world, &mut candidate);
    take::<WorldGrass>(world, &mut candidate);
    world.insert_resource(PathCache::default());
    world.remove_resource::<ModWatchdog>();
    if let Some(fault) = candidate.remove_resource::<ModWatchdog>() {
        world.insert_resource(fault);
    }
}

/// Verify only the next planned terrain footprints before publishing. The ordinary tick barrier
/// plans again and commits any rule faults once all its terrain reads have succeeded.
pub fn admit_resume(world: &mut World) -> Result<(), String> {
    if world.contains_resource::<ModWatchdog>() {
        return Ok(());
    }
    let Some(next) = world.resource::<SimTick>().get().checked_add(1) else {
        return Ok(());
    };
    let Some(mut pass) = super::super::plan(world, next) else {
        return Err("missing candidate runtime".into());
    };
    let extent = world.resource::<WorldGen>().config.chunk_extent();
    let chunks = super::super::admit(&mut pass, extent);
    world
        .resource_mut::<ChunkStore>()
        .prepare_chunks(chunks)
        .map_err(|e| e.to_string())
}

/// The next public systems' declared terrain sets for performance measurement. The normal
/// admission barrier still decides whether these read-only plans may run.
#[doc(hidden)]
pub fn planned_footprints(
    world: &mut World,
    next: u64,
) -> Result<noumena_mod_host::runtime::PlanPass, String> {
    super::ensure_base(world)?;
    let pass = super::super::plan(world, next).ok_or("no public rule runtime")?;
    if let Some(error) = pass.faults().first() {
        return Err(error.to_string());
    }
    Ok(pass)
}
