//! Developer-only edits that open a 3 × 3 shaft through two levels.

use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_world::{ChunkStore, MaterialRegistry, Shape, Tile, WorldGen};

/// Opens the two levels under and including `centre`, preserving any existing liquid and flags.
pub fn debug_breach(world: &mut World, centre: IVec3) -> Result<(), String> {
    let generator = world.resource::<WorldGen>();
    let config = &generator.config;
    if !(1..config.width as i32 - 1).contains(&centre.x)
        || !(1..config.depth as i32 - 1).contains(&centre.y)
        || !(1..config.levels as i32).contains(&centre.z)
    {
        return Err(format!(
            "the 3 × 3 breach at {centre} would leave the world"
        ));
    }
    let air = world
        .resource::<MaterialRegistry>()
        .index_of("noumena.base:air")
        .ok_or_else(|| "the world has no air material".to_owned())?;
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        for dz in [-1, 0] {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let at = centre + IVec3::new(dx, dy, dz);
                    let current = store.tile(generator, at);
                    let open = Tile::new(air, Shape::Open)
                        .with_liquid(current.liquid_kind(), current.liquid_depth())
                        .with_flags(current.flags());
                    if open != current {
                        store.set_tile(generator, at, open);
                    }
                }
            }
        }
    });
    Ok(())
}
