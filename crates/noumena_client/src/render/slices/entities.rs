//! Slice entities and the mesh and material assets they own.

use std::collections::HashMap;

use bevy::prelude::*;
use noumena_world::Tile;

use super::{SliceKey, SliceStore, liquid_mesh, mesh::TerrainHeights};
use crate::render::{fade::SliceLayer, world_to_render};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum LayerKind {
    Terrain,
    Liquid,
}

struct Drawable {
    entity: Entity,
    mesh: Option<Handle<Mesh>>,
    heights: Option<Box<TerrainHeights>>,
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
            heights: None,
        }
    }

    fn shading_matches(&self, next: Option<&TerrainHeights>, tiles: &[Tile]) -> bool {
        match (self.heights.as_deref(), next) {
            (Some(previous), Some(next)) => previous.same_shading(next, tiles),
            (None, None) => true,
            _ => false,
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
    debug: Option<Res<crate::menu::debug::DebugState>>,
    mut last_hillshade: Local<Option<bool>>,
) {
    let hillshade_on = debug.as_ref().is_none_or(|d| d.enable_hillshade);
    if *last_hillshade != Some(hillshade_on) {
        if last_hillshade.is_some() {
            store.mark_all_terrain_dirty();
        }
        *last_hillshade = Some(hillshade_on);
    }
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
            (changes.terrain || changes.shading || changes.liquid).then_some((key, changes))
        })
        .collect();
    for (key, changes) in changes {
        let (coord, level) = key;
        let Some(tiles) = store.tiles(coord, level) else {
            continue;
        };
        for (kind, dirty) in [
            (LayerKind::Terrain, changes.terrain || changes.shading),
            (LayerKind::Liquid, changes.liquid),
        ] {
            if !dirty {
                continue;
            }
            let layer = rendered
                .layers
                .entry((key, kind))
                .or_insert_with(|| Drawable::spawn(&mut commands, &mut materials, key, kind));
            let mesh = match kind {
                LayerKind::Terrain => {
                    let heights = TerrainHeights::sample(&store, coord, level, tiles);
                    if !changes.terrain && layer.shading_matches(heights.as_ref(), tiles) {
                        continue;
                    }
                    let mesh = heights.as_ref().and_then(|heights| {
                        heights.mesh_shaded(tiles, &store.colors, hillshade_on)
                    });
                    layer.heights = heights.map(Box::new);
                    mesh
                }
                LayerKind::Liquid => liquid_mesh(&store, coord, level),
            };
            layer.update_mesh(&mut commands, &mut meshes, mesh);
        }
    }
}
