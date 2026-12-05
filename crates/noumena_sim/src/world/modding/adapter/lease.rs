//! Moves the engine containers a pass needs out of the Bevy world and back. While they are
//! leased the world lacks them, so a pass runs only inside one exclusive system. [`Lease`]
//! returns them when dropped, also while unwinding: every invocation path puts the adapter back
//! in its slot first.
use super::{EngineAdapter, Grant, ModStorage, PathCache, native};
use crate::ecology::EcologyState;
use bevy_ecs::prelude::World;
use noumena_core::SimSeed;
use noumena_mod_host::{package::PackageSet, runtime::HostSlot};
pub(super) mod probe;
mod transaction;
mod world;
use noumena_world::{ChunkStore, MaterialRegistry, WorldGen};
use std::{
    cell::RefCell,
    sync::{Arc, atomic::AtomicU64},
};
use world::world_info;

pub(crate) struct Lease<'w> {
    world: &'w mut World,
    pub slot: HostSlot<EngineAdapter>,
}

impl<'w> Lease<'w> {
    /// Leases the containers for a pass at `tick`, under what `grant` allows its systems: terrain
    /// only within the footprints of a planned tick's run. A run pass (`run`) first moves the
    /// event log to `tick`; planning never changes it, so a refused tick leaves it as it was.
    pub fn take(
        world: &'w mut World,
        packages: Arc<PackageSet>,
        tick: u64,
        run: bool,
        grant: Arc<Grant>,
    ) -> Self {
        Self::acquire(world, packages, tick, run, grant, false)
    }

    /// Reload cannot reconcile pending native writes, advance events, or alter the allocator.
    pub fn for_reload(world: &'w mut World, packages: Arc<PackageSet>, tick: u64) -> Self {
        let grant = Arc::new(Grant::of(world, None));
        Self::acquire(world, packages, tick, false, grant, true)
    }

    fn acquire(
        world: &'w mut World,
        packages: Arc<PackageSet>,
        tick: u64,
        run: bool,
        grant: Arc<Grant>,
        reload: bool,
    ) -> Self {
        let info = world_info(world);
        let capacities = world
            .get_resource::<crate::ecology::EcologyConfig>()
            .map_or((0, 0), |cfg| (cfg.plants_per_chunk, cfg.animals_per_chunk));
        let seed = world.resource::<SimSeed>().0;
        // Check both before taking either, so a missing one never strands the other.
        let materials = world.contains_resource::<MaterialRegistry>();
        assert!(
            materials && world.contains_resource::<ModStorage>(),
            "mods installed"
        );
        let mut storage = (world.remove_resource::<ModStorage>()).expect("mod storage installed");
        if run {
            storage.events.advance_tick(tick);
        }
        let ecology = world.remove_resource::<EcologyState>();
        let materials = (world.remove_resource::<MaterialRegistry>()).expect("materials installed");
        let terrain = world.remove_resource::<ChunkStore>().map(RefCell::new);
        let cache = RefCell::new(world.remove_resource::<PathCache>().unwrap_or_default());
        let maps = RefCell::new(super::paths::Maps::new(grant.paths.working_set));
        let generator = world
            .remove_resource::<WorldGen>()
            .expect("a generated world");
        let adapter = EngineAdapter {
            packages,
            storage,
            materials,
            ecology,
            terrain,
            generator,
            grant,
            probe: world
                .get_resource::<super::ModProbe>()
                .copied()
                .map(probe::Measurement::new),
            spatial: AtomicU64::new(0),
            maps,
            cache,
            seed,
            tick,
            world: info,
            capacities,
            reload,
            invocation: None,
            staged: None,
            validated: None,
        };
        let slot = HostSlot::new(adapter);
        let mut lease = Self { world, slot };
        // Synced once leased, so that even a panic here returns every container.
        let adapter = lease.slot.as_mut().expect("just leased");
        if !reload && let Some(ecology) = &mut adapter.ecology {
            native::sync_in(&mut adapter.storage, ecology, adapter.packages.registry());
        }
        lease
    }
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        // Every invocation path returns the adapter; never panic again while unwinding.
        let slot = std::mem::replace(&mut self.slot, HostSlot::empty());
        match slot.into_inner() {
            Some(adapter) => {
                // Those that return without work first, so a panic syncing records strands
                // none of them.
                if let Some(store) = adapter.terrain {
                    self.world.insert_resource(store.into_inner());
                }
                self.world.insert_resource(adapter.cache.into_inner());
                self.world.insert_resource(adapter.materials);
                self.world.insert_resource(adapter.generator);
                if let Some(mut ecology) = adapter.ecology {
                    if !adapter.reload {
                        native::sync_out(&adapter.storage, &mut ecology);
                    }
                    self.world.insert_resource(ecology);
                }
                self.world.insert_resource(adapter.storage);
            }
            None if !std::thread::panicking() => panic!("a pass kept the leased containers"),
            None => {}
        }
    }
}

impl ModStorage {
    pub fn new(tick: u64) -> Self {
        Self {
            components: noumena_mod_host::storage::ComponentStore::new(),
            events: noumena_mod_host::storage::EventLog::new(tick),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecology::{EcologyConfig, seed_habitat};
    use noumena_world::{ChunkStore, WorldConfig};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn world(materials: bool) -> World {
        let (mut world, mut registry) = (World::new(), MaterialRegistry::default());
        let generator = WorldGen::new(0, WorldConfig::default(), &mut registry);
        world.insert_resource(generator.expect("default world"));
        world.insert_resource(SimSeed(0));
        world.insert_resource(ModStorage::new(0));
        world.insert_resource(ChunkStore::default());
        if materials {
            world.insert_resource(registry);
        }
        world
    }

    #[test]
    fn a_lease_returns_every_container_and_never_strands_one() {
        let packages = Arc::new(PackageSet::load(&[]).expect("no packages"));
        let mut whole = world(true);
        drop(Lease::take(
            &mut whole,
            packages.clone(),
            3,
            true,
            Arc::default(),
        ));
        assert_eq!(whole.resource::<ModStorage>().events.current_tick(), 3);
        assert!(whole.contains_resource::<MaterialRegistry>());
        assert!(whole.contains_resource::<ChunkStore>() && whole.contains_resource::<WorldGen>());
        let mut partial = world(false);
        let take = || {
            drop(Lease::take(
                &mut partial,
                packages.clone(),
                3,
                true,
                Arc::default(),
            ))
        };
        assert!(catch_unwind(AssertUnwindSafe(take)).is_err());
        assert!(
            partial.contains_resource::<ModStorage>(),
            "storage stays put"
        );
        assert!(partial.contains_resource::<ChunkStore>());
        let kept = catch_unwind(AssertUnwindSafe(|| {
            let mut lease = Lease::take(&mut whole, packages, 4, false, Arc::default());
            std::mem::replace(&mut lease.slot, HostSlot::empty())
        }));
        assert!(kept.is_err(), "a lease dropped without its adapter panics");
    }

    #[test]
    fn a_panic_while_syncing_records_still_returns_every_container() {
        let packages = Arc::new(PackageSet::load(&[]).expect("no packages"));
        let mut world = world(true);
        let (mut ecology, mut store) = (EcologyState::default(), ChunkStore::default());
        ecology.take_record_changes();
        let (generator, registry) = (world.resource(), world.resource());
        let config = EcologyConfig::default();
        seed_habitat(generator, &mut store, registry, &config, &mut ecology, 0).expect("plants");
        world.insert_resource(ecology);
        world.insert_resource(store);
        // No package defines the founders' species, so accounting their records panics.
        let take = || drop(Lease::take(&mut world, packages, 1, true, Arc::default()));
        assert!(catch_unwind(AssertUnwindSafe(take)).is_err());
        assert!(world.contains_resource::<EcologyState>());
        assert!(world.contains_resource::<ModStorage>());
        assert!(world.contains_resource::<MaterialRegistry>());
        assert!(world.contains_resource::<ChunkStore>() && world.contains_resource::<WorldGen>());
    }
}
