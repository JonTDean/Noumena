use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    window::PrimaryWindow,
};
use noumena_client::render::{RenderView, slices::SliceStore};
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};

pub fn key(world: &mut World, key_code: KeyCode, state: ButtonState) {
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .unwrap();
    let logical_key = match key_code {
        KeyCode::Escape => Key::Escape,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        _ => Key::Character("d".into()),
    };
    world.write_message(KeyboardInput {
        key_code,
        logical_key,
        state,
        text: None,
        repeat: false,
        window,
    });
}

pub fn full(world: &World, view: RenderView) -> bool {
    if view.max == view.min {
        return false;
    }
    let store = world.resource::<SliceStore>();
    ((view.level - 4).max(0)..=view.level).all(|z| {
        (view.min.y.div_euclid(CHUNK_SIZE_XY)..=(view.max.y - 1).div_euclid(CHUNK_SIZE_XY)).all(
            |y| {
                (view.min.x.div_euclid(CHUNK_SIZE_XY)..=(view.max.x - 1).div_euclid(CHUNK_SIZE_XY))
                    .all(|x| {
                        store
                            .tiles(
                                ChunkCoord::of(IVec3::new(x * CHUNK_SIZE_XY, y * CHUNK_SIZE_XY, z)),
                                z,
                            )
                            .is_some()
                    })
            },
        )
    })
}
