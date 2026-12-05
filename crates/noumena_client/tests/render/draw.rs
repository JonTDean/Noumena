use bevy::{color::ColorToComponents, prelude::*};
use noumena_client::render::{RenderView, slices::SliceStore};
use noumena_server::ServerMessage;
use noumena_world::{LiquidKind, MaterialIndex, Shape, Tile, WorldConfig};

use super::{fixtures::*, geometry::colors};

#[path = "draw/fade.rs"]
mod fade;

#[test]
fn slice_update_rebuilds_only_its_slice() {
    let mut app = view_app(2, [0, 0], [64, 32]);
    let left = coord(0, 2);
    let right = coord(1, 2);
    let wet = floor().with_liquid(LiquidKind::Water, 1);
    let terrain_at = Vec3::ZERO;
    let water_at = Vec3::Z;
    let other_at = Vec3::new(32.0, 0.0, 0.0);
    deliver(
        &mut app,
        vec![sparse(left, 2, 0, wet), full(right, 2, floor())],
    );
    let (_, ground, _) = layer(app.world_mut(), terrain_at);
    let (_, water, _) = layer(app.world_mut(), water_at);
    let (_, other, _) = layer(app.world_mut(), other_at);

    deliver(
        &mut app,
        vec![delta(
            left,
            2,
            vec![(0, wet.with_liquid(LiquidKind::Water, 3).bits())],
        )],
    );
    let (_, new_water, _) = layer(app.world_mut(), water_at);
    assert_ne!(new_water, water);
    assert_eq!(layer(app.world_mut(), terrain_at).1, ground);
    assert_eq!(layer(app.world_mut(), other_at).1, other);

    let basalt = Tile::new(MaterialIndex(2), Shape::Floor);
    deliver(&mut app, vec![delta(left, 2, vec![(33, basalt.bits())])]);
    assert_ne!(layer(app.world_mut(), terrain_at).1, ground);
    assert_eq!(layer(app.world_mut(), water_at).1, new_water);
    assert_eq!(layer(app.world_mut(), other_at).1, other);
    assert!(!app.world().resource::<Assets<Mesh>>().contains(ground));
}

#[test]
fn level_changes_fade_by_material_and_keep_tile_meshes() {
    let mut app = view_app(2, [0, 32], [32, 64]);
    let key = noumena_world::ChunkCoord(IVec3::new(0, 1, 0));
    deliver(
        &mut app,
        vec![full(key, 2, floor().with_liquid(LiquidKind::Water, 1))],
    );
    let terrain = layer(app.world_mut(), Vec3::new(0.0, -32.0, 0.0));
    let water = layer(app.world_mut(), Vec3::new(0.0, -32.0, 1.0));

    app.world_mut().resource_mut::<RenderView>().level = 3;
    app.update();
    assert_eq!(layer(app.world_mut(), Vec3::new(0.0, -32.0, -2.0)), terrain);
    assert_eq!(layer(app.world_mut(), Vec3::new(0.0, -32.0, -1.0)), water);
    let materials = app.world().resource::<Assets<ColorMaterial>>();
    for id in [terrain.2, water.2] {
        assert_eq!(materials.get(id).unwrap().color.alpha(), 0.75);
    }

    app.world_mut().resource_mut::<RenderView>().level = 7;
    app.update();
    assert!(app.world().get_entity(terrain.0).is_err());
    assert!(app.world().get_entity(water.0).is_err());
    assert!(!app.world().resource::<Assets<Mesh>>().contains(water.1));
    assert!(
        !app.world()
            .resource::<Assets<ColorMaterial>>()
            .contains(terrain.2)
    );
}

#[test]
fn rejected_reset_suspends_slice_packets_until_a_valid_reset() {
    let mut app = view_app(2, [0, 0], [32, 32]);
    let key = coord(0, 2);
    deliver(&mut app, vec![full(key, 2, floor())]);
    let original = layer(app.world_mut(), Vec3::ZERO);
    let reset = |ids: [&str; 2]| ServerMessage::WorldReset {
        content: noumena_sim::base_packages(&[]).unwrap().content_identity(),
        view: None,
        seed: 20,
        config: WorldConfig::default(),
        materials: ids.map(str::to_owned).to_vec(),
    };
    let basalt = Tile::new(MaterialIndex(0), Shape::Floor);
    for invalid in [
        ["noumena.base:basalt", "noumena.test:unknown"],
        ["noumena.base:air", "noumena.base:air"],
    ] {
        for batch in [
            vec![reset(invalid), full(key, 2, basalt)],
            vec![delta(key, 2, vec![(0, open().bits())])],
        ] {
            deliver(&mut app, batch);
            assert_eq!(
                app.world().resource::<SliceStore>().tiles(key, 2).unwrap()[0],
                floor()
            );
            assert_eq!(layer(app.world_mut(), Vec3::ZERO), original);
            assert!(app.world().resource::<Assets<Mesh>>().contains(original.1));
            assert!(
                app.world()
                    .resource::<Assets<ColorMaterial>>()
                    .contains(original.2)
            );
        }
    }

    deliver(
        &mut app,
        vec![
            reset(["noumena.base:basalt", "noumena.base:air"]),
            full(key, 2, basalt),
        ],
    );
    assert!(app.world().get_entity(original.0).is_err());
    assert!(!app.world().resource::<Assets<Mesh>>().contains(original.1));
    assert!(
        !app.world()
            .resource::<Assets<ColorMaterial>>()
            .contains(original.2)
    );
    let replacement = layer(app.world_mut(), Vec3::ZERO);
    assert_ne!(replacement.0, original.0);
    let mesh = app
        .world()
        .resource::<Assets<Mesh>>()
        .get(replacement.1)
        .unwrap();
    let color = Color::srgb_u8(70, 72, 78).to_linear().to_f32_array();
    assert_eq!(colors(mesh)[0], color);

    let air = Tile::new(MaterialIndex(1), Shape::Open);
    deliver(&mut app, vec![delta(key, 2, vec![(0, air.bits())])]);
    assert_eq!(
        app.world().resource::<SliceStore>().tiles(key, 2).unwrap()[0],
        air
    );
}

fn layer(world: &mut World, at: Vec3) -> (Entity, AssetId<Mesh>, AssetId<ColorMaterial>) {
    world
        .query::<(Entity, &Transform, &Mesh2d, &MeshMaterial2d<ColorMaterial>)>()
        .iter(world)
        .find_map(|(entity, transform, mesh, material)| {
            (transform.translation == at).then_some((entity, mesh.0.id(), material.0.id()))
        })
        .unwrap_or_else(|| panic!("missing mesh at {at}"))
}

#[test]
fn arrival_edits_and_eviction_rebuild_border_shading() {
    let mut app = view_app(16, [0, 0], [64, 32]);
    let west = coord(0, 16);
    let east = coord(1, 15);
    deliver(&mut app, vec![full(west, 16, floor())]);
    assert_eq!(terrain_vertices(&mut app), 4 * 1024);

    deliver(&mut app, vec![sparse(east, 15, 0, floor())]);
    assert_eq!(terrain_vertices(&mut app), 4 * 1024 + 4);

    deliver(&mut app, vec![delta(east, 15, vec![(0, open().bits())])]);
    assert_eq!(terrain_vertices(&mut app), 4 * 1024);

    deliver(&mut app, vec![delta(east, 15, vec![(0, floor().bits())])]);
    assert_eq!(terrain_vertices(&mut app), 4 * 1024 + 4);

    app.world_mut().resource_mut::<RenderView>().max.x = 32;
    app.update();
    assert_eq!(terrain_vertices(&mut app), 4 * 1024);
}

#[test]
fn a_corner_delta_rebuilds_the_diagonally_adjacent_slice() {
    let mut app = view_app(2, [0, 0], [64, 64]);
    let northwest = coord(0, 2);
    let southeast = noumena_world::ChunkCoord(IVec3::new(1, 1, 0));
    deliver(
        &mut app,
        vec![
            sparse(northwest, 2, 1023, floor()),
            full(southeast, 1, open()),
        ],
    );
    let before = layer(app.world_mut(), Vec3::ZERO).1;
    deliver(
        &mut app,
        vec![delta(southeast, 1, vec![(0, floor().bits())])],
    );
    assert_ne!(layer(app.world_mut(), Vec3::ZERO).1, before);
}

fn terrain_vertices(app: &mut App) -> usize {
    let (_, mesh, _) = layer(app.world_mut(), Vec3::ZERO);
    app.world()
        .resource::<Assets<Mesh>>()
        .get(mesh)
        .unwrap()
        .count_vertices()
}
