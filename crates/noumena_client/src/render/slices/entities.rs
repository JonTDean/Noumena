//! Slice entities and the mesh and material assets they own.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{SliceKey, SliceStore, liquid_mesh, terrain_mesh};
use crate::render::{fade::SliceLayer, world_to_render};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum LayerKind {
    Terrain,
    Liquid,
}

struct Drawable {
    entity: Entity,
    mesh: Option<Handle<Mesh>>,
    material: Handle<ColorMaterial>,
}

#[derive(Default, Resource)]
pub(in crate::render) struct RenderedSlices {
    generation: u64,
    layers: HashMap<(SliceKey, LayerKind), Drawable>,
}

impl Drawable {
    fn spawn(
        commands: &mut Commands,
        materials: &mut Assets<ColorMaterial>,
        (coord, level): SliceKey,
        kind: LayerKind,
    ) -> Self {
        let offset = match kind {
            LayerKind::Terrain => 0.0,
            LayerKind::Liquid => 1.0,
        };
        let origin = world_to_render(coord.origin().xy().as_vec2());
        let material = materials.add(ColorMaterial::default());
        let entity = commands
            .spawn((
                SliceLayer { level, offset },
                Transform::from_translation(origin.extend(offset)),
                MeshMaterial2d(material.clone()),
            ))
            .id();
        Self {
            entity,
            material,
            mesh: None,
        }
    }

    fn update_mesh(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        mesh: Option<Mesh>,
    ) {
        if let Some(old) = self.mesh.take() {
            meshes.remove(old.id());
        }
        self.mesh = mesh.map(|mesh| meshes.add(mesh));
        let visibility = if self.mesh.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        commands
            .entity(self.entity)
            .insert((Mesh2d(self.mesh.clone().unwrap_or_default()), visibility));
    }
}

pub(in crate::render) fn spawn_or_update(
    mut commands: Commands,
    mut store: ResMut<SliceStore>,
    mut rendered: ResMut<RenderedSlices>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let reset = rendered.generation != store.generation;
    rendered.generation = store.generation;
    rendered.layers.retain(|(key, _), layer| {
        if !reset && store.slices.contains_key(key) {
            return true;
        }
        commands.entity(layer.entity).despawn();
        if let Some(mesh) = &layer.mesh {
            meshes.remove(mesh.id());
        }
        materials.remove(layer.material.id());
        false
    });

    let changes: Vec<_> = store
        .slices
        .iter_mut()
        .filter_map(|(&key, slice)| {
            let changes = std::mem::take(&mut slice.changes);
            (changes.terrain || changes.liquid).then_some((key, changes))
        })
        .collect();
    for (key, changes) in changes {
        let (coord, level) = key;
        for (kind, dirty) in [
            (LayerKind::Terrain, changes.terrain),
            (LayerKind::Liquid, changes.liquid),
        ] {
            if !dirty {
                continue;
            }
            let mesh = match kind {
                LayerKind::Terrain => terrain_mesh(&store, coord, level),
                LayerKind::Liquid => liquid_mesh(&store, coord, level),
            };
            let layer = rendered
                .layers
                .entry((key, kind))
                .or_insert_with(|| Drawable::spawn(&mut commands, &mut materials, key, kind));
            layer.update_mesh(&mut commands, &mut meshes, mesh);
        }
    }
}
