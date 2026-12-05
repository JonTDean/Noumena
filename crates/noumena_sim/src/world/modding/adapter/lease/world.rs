use super::EngineAdapter;
use crate::ecology::{EcologyState, RequestedView};
use bevy_ecs::world::World;
use noumena_mod_sdk::{Bounds, Coord, WorldInfo, WorldMetadata};
use noumena_world::WorldGen;

/// The world's tile extent and, once established, its habitat over every level, half-open as
/// all bounds are.
pub(super) fn world_info(world: &World) -> WorldInfo {
    let config = &world.resource::<WorldGen>().config;
    let levels = config.levels as i32;
    let max = Coord {
        x: config.width as i32,
        y: config.depth as i32,
        z: levels,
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
            // The habitat includes its maximum tile.
            max: Coord {
                x: h.max.x + 1,
                y: h.max.y + 1,
                z: levels,
            },
        });
    let active = world
        .get_resource::<RequestedView>()
        .and_then(|view| view.bounds())
        .map(|(low, high)| {
            let corner = |chunk: bevy_math::IVec3| Coord {
                x: chunk
                    .x
                    .saturating_mul(noumena_world::CHUNK_SIZE_XY)
                    .clamp(0, max.x),
                y: chunk
                    .y
                    .saturating_mul(noumena_world::CHUNK_SIZE_XY)
                    .clamp(0, max.y),
                z: chunk
                    .z
                    .saturating_mul(noumena_world::CHUNK_SIZE_Z)
                    .clamp(0, max.z),
            };
            Bounds {
                min: corner(low.0 - 1),
                max: corner(high.0 + 2),
            }
        });
    WorldInfo {
        extent,
        habitat,
        active,
    }
}

impl EngineAdapter {
    pub(in super::super) fn metadata(&self) -> WorldMetadata {
        let definitions = self.packages.registry().names().count();
        let store = &self.storage.components;
        let last_entity = self
            .staged
            .as_ref()
            .map_or_else(|| store.last_entity_id(), |tx| tx.last_entity_id(store));
        WorldMetadata {
            definitions: u32::try_from(definitions).expect("registry IDs fit u32"),
            plants_per_chunk: self.capacities.0,
            animals_per_chunk: self.capacities.1,
            last_entity,
        }
    }
}
