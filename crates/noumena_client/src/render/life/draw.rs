use super::{
    Key, LifeStore,
    presentation::{ClientMods, pointer_input},
};
use crate::ClientModStatus;
use crate::render::{RenderView, fade::SliceLayer, world_to_render};
use bevy::prelude::*;
use std::collections::HashMap;

/// One generated mesh for the inhabitants of a populated chunk level.
#[derive(Component)]
pub struct LifeBatch {
    pub plants: usize,
    /// Number of animal instances, including externally defined species.
    pub grazers: usize,
}

#[derive(Resource, Default)]
pub(in crate::render) struct DrawnLife(HashMap<Key, (Entity, Handle<Mesh>, Handle<ColorMaterial>)>);

#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::render) struct PresentationInput<'w> {
    catalog: Res<'w, ClientMods>,
    buttons: Option<Res<'w, ButtonInput<MouseButton>>>,
    status: ResMut<'w, ClientModStatus>,
}

#[allow(clippy::too_many_arguments)]
pub(in crate::render) fn draw(
    mut commands: Commands,
    view: Res<RenderView>,
    mut store: ResMut<LifeStore>,
    mut drawn: ResMut<DrawnLife>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut presentation: PresentationInput,
    debug: Option<Res<crate::menu::debug::DebugState>>,
    mut last_filter: Local<(bool, bool, bool)>,
) {
    if view.is_changed() {
        store.evict(*view);
    }
    let filter = debug.as_ref().map_or((true, true, true), |d| {
        (d.show_plants, d.show_animals, d.show_mod_draws)
    });
    if *last_filter != filter {
        if *last_filter != (false, false, false) {
            store.redraw();
        }
        *last_filter = filter;
    }
    let input = pointer_input(presentation.buttons.as_deref());
    if !input.is_empty()
        && presentation
            .catalog
            .current()
            .is_some_and(|catalog| !catalog.rules.is_empty())
    {
        store.redraw();
    }
    for key @ (coord, level) in std::mem::take(&mut store.dirty) {
        let layer = drawn.0.remove(&key);
        let Some((population, catalog)) =
            store.slices.get(&key).zip(presentation.catalog.current())
        else {
            if let Some((entity, mesh, material)) = layer {
                commands.entity(entity).despawn();
                meshes.remove(mesh.id());
                materials.remove(material.id());
            }
            continue;
        };
        let mut notice = String::new();
        let (geometry, batch) = catalog.geometry_filtered(
            key,
            store.ticks[&key],
            population,
            &input,
            filter,
            &mut notice,
        );
        if !notice.is_empty() {
            presentation.status.0 = notice;
        }
        let Some(built) = geometry.finish() else {
            if let Some((entity, mesh, material)) = layer {
                commands.entity(entity).despawn();
                meshes.remove(mesh.id());
                materials.remove(material.id());
            }
            continue;
        };
        let mesh = meshes.add(built);
        let (entity, material) = if let Some((entity, old, material)) = layer {
            meshes.remove(old.id());
            (entity, material)
        } else {
            let material = materials.add(ColorMaterial::default());
            let origin = world_to_render(coord.origin().xy().as_vec2());
            let offset = 1.5;
            let entity = commands
                .spawn((
                    SliceLayer { level, offset },
                    Transform::from_translation(origin.extend(offset)),
                    MeshMaterial2d(material.clone()),
                ))
                .id();
            (entity, material)
        };
        commands
            .entity(entity)
            .insert((Mesh2d(mesh.clone()), batch));
        drawn.0.insert(key, (entity, mesh, material));
    }
}
