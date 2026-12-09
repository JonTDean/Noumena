//! Live colony state projection and batched procedural pawn sprite rendering.

mod decode;

use crate::ServerMessages;
use crate::render::{
    RenderView,
    character::{ActionState, CharacterAtlasCache, CharacterSpec, Direction},
    fade::{FADE_LEVELS, SliceLayer},
    world_to_render,
};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use decode::{decode_blueprint, decode_item, decode_meta, decode_pawn, decode_zone};
use noumena_mod_sdk::schema::{Facing, PawnAction};
use noumena_server::ServerMessage;
use std::collections::HashMap;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct PawnView {
    pub id: u64,
    pub pos: IVec3,
    pub facing: Facing,
    pub action: PawnAction,
    pub is_hero: bool,
    pub calling: u8,
    pub skills: [u8; 5],
    pub needs: [u16; 4],
    pub mood: u8,
    pub health: u8,
    pub work_priorities: [u8; 5],
    pub inventory: [u16; 7],
    pub name: String,
    pub spec: CharacterSpec,
}

#[derive(Resource, Default, Clone, Debug)]
pub struct ColonyView {
    pub tick: u64,
    pub pawns: Vec<PawnView>,
    pub blueprints: Vec<(u64, IVec3, u8, bool)>,
    pub items: Vec<(u64, IVec3, u8, u16)>,
    pub zones: Vec<(IVec3, IVec3, u8)>,
    pub avatar_mode: bool,
    pub avatar_entity: u64,
    pub selected_ids: Vec<u64>,
}

#[derive(Resource, Default)]
pub(crate) struct DrawnPawns(HashMap<i32, (Entity, Handle<Mesh>, Handle<ColorMaterial>)>);

pub(crate) fn receive_colony_snapshot(
    messages: Res<ServerMessages>,
    mut colony: ResMut<ColonyView>,
) {
    if messages.0.is_empty() || !messages.is_changed() {
        return;
    }
    for msg in &messages.0 {
        match msg {
            ServerMessage::WorldReset { .. } => *colony = ColonyView::default(),
            ServerMessage::ColonySnapshot(snap) => {
                let appearances: HashMap<u64, CharacterSpec> = snap
                    .appearances
                    .iter()
                    .filter_map(|(id, bytes)| {
                        serde_json::from_slice::<CharacterSpec>(bytes)
                            .ok()
                            .map(|s| (*id, s))
                    })
                    .collect();
                colony.tick = snap.tick;
                colony.pawns = snap
                    .pawns
                    .iter()
                    .filter_map(|(id, bytes)| decode_pawn(*id, bytes, appearances.get(id)))
                    .collect();
                colony.blueprints = snap
                    .blueprints
                    .iter()
                    .filter_map(|(id, b)| {
                        decode_blueprint(b).map(|(p, t, built)| (*id, p, t, built))
                    })
                    .collect();
                colony.items = snap
                    .items
                    .iter()
                    .filter_map(|(id, b)| decode_item(b).map(|(p, k, n)| (*id, p, k, n)))
                    .collect();
                colony.zones = snap
                    .zones
                    .iter()
                    .filter_map(|(_, b)| decode_zone(b))
                    .collect();
                if let Some(meta) = &snap.meta
                    && let Some((mode, ent)) = decode_meta(meta)
                {
                    colony.avatar_mode = mode;
                    colony.avatar_entity = ent;
                }
                if colony.selected_ids.is_empty()
                    && let Some(first_id) = colony.pawns.first().map(|p| p.id)
                {
                    colony.selected_ids.push(first_id);
                }
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_pawns(
    mut commands: Commands,
    view: Res<RenderView>,
    colony: Res<ColonyView>,
    time: Option<Res<Time>>,
    mut atlas: Option<ResMut<CharacterAtlasCache>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut drawn: ResMut<DrawnPawns>,
) {
    let (Some(atlas), Some(images)) = (atlas.as_deref_mut(), images.as_deref_mut()) else {
        return;
    };
    let elapsed = time.as_ref().map_or(0.0, |t| t.elapsed_secs());
    let min_z = view.level.saturating_sub(FADE_LEVELS);
    let mut by_level: HashMap<i32, Vec<&PawnView>> = HashMap::new();
    for p in &colony.pawns {
        if (min_z..=view.level).contains(&p.pos.z)
            && p.pos.x >= view.min.x
            && p.pos.x < view.max.x
            && p.pos.y >= view.min.y
            && p.pos.y < view.max.y
        {
            by_level.entry(p.pos.z).or_default().push(p);
        }
    }
    let stale: Vec<i32> = drawn
        .0
        .keys()
        .copied()
        .filter(|lvl| !by_level.contains_key(lvl))
        .collect();
    for lvl in stale {
        if let Some((ent, mesh, mat)) = drawn.0.remove(&lvl) {
            commands.entity(ent).despawn();
            meshes.remove(mesh.id());
            materials.remove(mat.id());
        }
    }
    for (level, list) in by_level {
        let mut pos = Vec::with_capacity(list.len() * 4);
        let mut uvs = Vec::with_capacity(list.len() * 4);
        let mut idx = Vec::with_capacity(list.len() * 6);
        for p in list {
            let dir = Direction::from_facing(p.facing);
            let act = ActionState::from_pawn_action(p.action);
            let [u0, v0, u1, v1] = atlas.uv_for(&p.spec, dir, act, elapsed, images);
            let c = world_to_render(Vec2::new(p.pos.x as f32 + 0.5, p.pos.y as f32 + 0.5));
            let base = pos.len() as u32;
            pos.extend_from_slice(&[
                [c.x - 0.85, c.y - 0.35, 0.0],
                [c.x + 0.85, c.y - 0.35, 0.0],
                [c.x + 0.85, c.y + 1.33, 0.0],
                [c.x - 0.85, c.y + 1.33, 0.0],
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
        if let Some((ent, old, _)) = drawn.0.get_mut(&level) {
            meshes.remove(old.id());
            *old = handle.clone();
            commands.entity(*ent).insert(Mesh2d(handle));
        } else {
            let offset = 1.8;
            let mat = materials.add(ColorMaterial {
                texture: Some(atlas.atlas.clone()),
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
            drawn.0.insert(level, (ent, handle, mat));
        }
    }
}
