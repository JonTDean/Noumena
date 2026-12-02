//! Moves the engine containers a pass needs out of the Bevy world and back. While they are
//! leased the world lacks them, so a pass runs only inside one exclusive system. [`Lease`]
//! returns them when dropped, also while unwinding: every invocation path puts the adapter back
//! in its slot first.
use super::{EngineAdapter, ModStorage};
use crate::ecology::EcologyState;
use bevy_ecs::prelude::World;
use noumena_core::SimSeed;
use noumena_mod_host::{package::PackageSet, runtime::HostSlot};
use noumena_mod_sdk::{Bounds, Coord, WorldInfo};
use noumena_world::{MaterialRegistry, WorldGen};
use std::sync::Arc;

pub(crate) struct Lease<'w> {
    world: &'w mut World,
    pub slot: HostSlot<EngineAdapter>,
}

impl<'w> Lease<'w> {
    /// Leases the containers for a pass at `tick`. A run pass (`run`) first moves the event log
    /// to `tick`; planning never changes it, so a refused tick leaves it as it was.
    pub fn take(world: &'w mut World, packages: Arc<PackageSet>, tick: u64, run: bool) -> Self {
        let info = world_info(world);
        let seed = world.resource::<SimSeed>().0;
        let mut storage = (world.remove_resource::<ModStorage>()).expect("mod storage installed");
        if run {
            storage.events.advance_tick(tick);
        }
        let materials = (world.remove_resource::<MaterialRegistry>()).expect("materials installed");
        let adapter = EngineAdapter {
            packages,
            storage,
            materials,
            seed,
            tick,
            world: info,
            invocation: None,
            staged: None,
            validated: None,
        };
        let slot = HostSlot::new(adapter);
        Self { world, slot }
    }
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        // Every invocation path returns the adapter; never panic again while unwinding.
        let slot = std::mem::replace(&mut self.slot, HostSlot::empty());
        if let Some(adapter) = slot.into_inner() {
            self.world.insert_resource(adapter.storage);
            self.world.insert_resource(adapter.materials);
        }
    }
}

/// The world's tile extent and, once established, its habitat over every level.
fn world_info(world: &World) -> WorldInfo {
    let config = &world.resource::<WorldGen>().config;
    let top = config.levels as i32 - 1;
    let max = Coord {
        x: config.width as i32 - 1,
        y: config.depth as i32 - 1,
        z: top,
    };
    let extent = Bounds {
        min: Coord { x: 0, y: 0, z: 0 },
        max,
    };
    let habitat = (world.get_resource::<EcologyState>())
        .and_then(EcologyState::habitat)
        .map(|h| Bounds {
            min: Coord {
                x: h.min.x,
                y: h.min.y,
                z: 0,
            },
            max: Coord {
                x: h.max.x,
                y: h.max.y,
                z: top,
            },
        });
    WorldInfo {
        extent,
        habitat,
        active: None,
    }
}
