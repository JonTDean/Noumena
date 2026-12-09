//! Batched in-world sprite renderer for dropped items and placeable/interactable fixtures & ghosts.

use super::{IconCatalog, IconId};
use crate::render::{
    RenderView,
    fade::{FADE_LEVELS, SliceLayer},
    life::pawns::ColonyView,
    world_to_render,
};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use noumena_mod_sdk::schema::{ItemKind, StructureKind};
use std::collections::HashMap;

type LayerKey = (i32, bool);
type DrawnEntry = (Entity, Handle<Mesh>, Handle<ColorMaterial>);
type SpriteEntry = (IVec3, IconId, f32);

#[derive(Resource, Default)]
pub(crate) struct DrawnWorldObjects(HashMap<LayerKey, DrawnEntry>);

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_world_objects(
    mut commands: Commands,
    view: Res<RenderView>,
    colony: Res<ColonyView>,
    catalog: Option<Res<IconCatalog>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut drawn: ResMut<DrawnWorldObjects>,
) {
    let Some(catalog) = catalog else {
        return;
    };
    let min_z = view.level.saturating_sub(FADE_LEVELS);
    let mut batches: HashMap<LayerKey, Vec<SpriteEntry>> = HashMap::new();
    for &(_, pos, kind, _) in &colony.items {
        if in_bounds(pos, min_z, &view)
            && let Some(item) = ItemKind::from_u8(kind)
        {
            batches
                .entry((pos.z, false))
                .or_default()
                .push((pos, IconId::from_item(item), 0.36));
        }
    }
    for &(_, pos, kind, built) in &colony.blueprints {
        if in_bounds(pos, min_z, &view)
            && let Some(structure) = StructureKind::from_u8(kind)
        {
            batches.entry((pos.z, !built)).or_default().push((
                pos,
                IconId::from_structure(structure),
                0.48,
            ));
        }
    }
    let stale: Vec<(i32, bool)> = drawn
        .0
        .keys()
        .copied()
        .filter(|k| !batches.contains_key(k))
        .collect();
    for key in stale {
        if let Some((ent, mesh, mat)) = drawn.0.remove(&key) {
            commands.entity(ent).despawn();
            meshes.remove(mesh.id());
            materials.remove(mat.id());
        }
    }
    for ((level, is_ghost), list) in batches {
        let mut pos = Vec::with_capacity(list.len() * 4);
        let mut uvs = Vec::with_capacity(list.len() * 4);
        let mut idx = Vec::with_capacity(list.len() * 6);
        for (tile, icon, half) in list {
            let [u0, v0, u1, v1] = catalog.uv_for(icon);
            let c = world_to_render(Vec2::new(tile.x as f32 + 0.5, tile.y as f32 + 0.5));
            let base = pos.len() as u32;
            pos.extend_from_slice(&[
                [c.x - half, c.y - half, 0.0],
                [c.x + half, c.y - half, 0.0],
                [c.x + half, c.y + half, 0.0],
                [c.x - half, c.y + half, 0.0],
            ]);
            uvs.extend_from_slice(&[[u0, v1], [u1, v1], [u1, v0], [u0, v0]]);
            idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_indices(Indices::U32(idx));
        let handle = meshes.add(mesh);
        if let Some((ent, old, _)) = drawn.0.get_mut(&(level, is_ghost)) {
            meshes.remove(old.id());
            *old = handle.clone();
            commands.entity(*ent).insert(Mesh2d(handle));
        } else {
            let offset = if is_ghost { 1.66 } else { 1.68 };
            let color = if is_ghost {
                Color::srgba(0.65, 0.90, 1.0, 0.72)
            } else {
                Color::WHITE
            };
            let mat = materials.add(ColorMaterial {
                color,
                texture: Some(catalog.atlas.clone()),
                ..default()
            });
            let ent = commands
                .spawn((
                    SliceLayer { level, offset },
                    Transform::from_xyz(0.0, 0.0, offset),
                    Mesh2d(handle.clone()),
                    MeshMaterial2d(mat.clone()),
                ))
                .id();
            drawn.0.insert((level, is_ghost), (ent, handle, mat));
        }
    }
}

fn in_bounds(pos: IVec3, min_z: i32, view: &RenderView) -> bool {
    (min_z..=view.level).contains(&pos.z)
        && pos.x >= view.min.x
        && pos.x < view.max.x
        && pos.y >= view.min.y
        && pos.y < view.max.y
}
