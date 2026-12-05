use super::{Key, LifeStore, Population};
use crate::render::{RenderView, fade::SliceLayer, slices::Geometry, world_to_render};
use bevy::prelude::*;
use noumena_server::LifeState;
use noumena_world::CHUNK_SIZE_XY;
use std::collections::HashMap;

/// One generated mesh for the inhabitants of a populated chunk level.
#[derive(Component)]
pub struct LifeBatch {
    pub plants: usize,
    pub grazers: usize,
}

#[derive(Resource, Default)]
pub(in crate::render) struct DrawnLife(HashMap<Key, (Entity, Handle<Mesh>, Handle<ColorMaterial>)>);

pub(in crate::render) fn draw(
    mut commands: Commands,
    view: Res<RenderView>,
    mut store: ResMut<LifeStore>,
    mut drawn: ResMut<DrawnLife>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if view.is_changed() {
        store.evict(*view);
    }
    for key @ (coord, level) in std::mem::take(&mut store.dirty) {
        let layer = drawn.0.remove(&key);
        let Some(population) = store.slices.get(&key) else {
            if let Some((entity, mesh, material)) = layer {
                commands.entity(entity).despawn();
                meshes.remove(mesh.id());
                materials.remove(material.id());
            }
            continue;
        };
        let (geometry, batch) = geometry(population);
        let mesh = meshes.add(geometry.finish().expect("occupied level has geometry"));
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

fn geometry(population: &Population) -> (Geometry, LifeBatch) {
    let mut mesh = Geometry::default();
    let mut batch = LifeBatch {
        plants: 0,
        grazers: 0,
    };
    // Draw rooted plants first so grazers sharing a food tile remain visible.
    for animals in [false, true] {
        for record in population
            .values()
            .map(|occupant| &occupant.record)
            .filter(|e| matches!(e.kind, LifeState::Animal { .. }) == animals)
        {
            let x = f32::from(record.tile % CHUNK_SIZE_XY as u16);
            let y = f32::from(record.tile / CHUNK_SIZE_XY as u16);
            let mut rect = |l, t, r, b, color| mesh.quad([x + l, y + t, x + r, y + b], color);
            match record.kind {
                LifeState::Plant { biomass } => {
                    batch.plants += 1;
                    let tip = if biomass == 0 { 0.54 } else { 0.13 };
                    rect(0.18, 0.58, 0.82, 0.84, [37, 64, 27, 255]);
                    rect(0.19, tip + 0.12, 0.34, 0.64, [164, 192, 68, 255]);
                    rect(0.42, tip, 0.58, 0.73, [220, 224, 104, 255]);
                    rect(0.67, tip + 0.10, 0.82, 0.66, [180, 201, 73, 255]);
                }
                LifeState::Animal { resting } => {
                    batch.grazers += 1;
                    let feet = if resting { 0.69 } else { 0.90 };
                    rect(0.20, 0.48, 0.34, feet, [74, 43, 31, 255]);
                    rect(0.57, 0.48, 0.70, feet, [74, 43, 31, 255]);
                    rect(0.10, 0.31, 0.73, 0.65, [168, 87, 50, 255]);
                    rect(0.14, 0.29, 0.56, 0.42, [237, 187, 117, 255]);
                    rect(0.63, 0.18, 0.89, 0.49, [251, 217, 162, 255]);
                    rect(0.74, 0.24, 0.82, 0.32, [55, 41, 32, 255]);
                }
            }
        }
    }
    (mesh, batch)
}
