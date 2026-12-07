use bevy::{color::ColorToComponents, mesh::VertexAttributeValues, prelude::*};
use noumena_client::render::{
    slices::{SliceStore, liquid_mesh, terrain_mesh},
    world_to_render,
};
use noumena_server::ServerMessage;
use noumena_world::{ChunkCoord, LiquidKind, MaterialIndex, Shape, Tile, WorldConfig};

use super::fixtures::*;

#[test]
fn x_fastest_tiles_are_one_unit_wide_and_world_north_is_render_up() {
    let mut app = view_app(2, [0, 32], [32, 64]);
    let chunk = ChunkCoord(IVec3::new(0, 1, 0));
    deliver(&mut app, vec![full(chunk, 2, floor())]);
    let store = app.world().resource::<SliceStore>();
    let mesh = terrain_mesh(store, chunk, 2).unwrap();
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing positions")
    };
    let north_west = world_to_render(Vec2::new(1.0, 33.0));
    assert_eq!(north_west, Vec2::new(1.0, -33.0));
    assert_eq!(
        &positions[33 * 4..34 * 4],
        &[
            [1.0, -2.0, 0.0],
            [2.0, -2.0, 0.0],
            [2.0, -1.0, 0.0],
            [1.0, -1.0, 0.0],
        ],
    );
}

#[test]
fn a_drop_darkens_only_the_facing_edge_across_chunk_boundaries() {
    let mut app = view_app(2, [0, 0], [64, 32]);
    let west = coord(0, 2);
    deliver(
        &mut app,
        vec![full(west, 2, floor()), sparse(coord(1, 1), 1, 0, floor())],
    );
    let mesh = terrain_mesh(app.world().resource::<SliceStore>(), west, 2).unwrap();
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing positions");
    };
    let colors = colors(&mesh);
    assert_eq!(positions.len(), 4 * 1024 + 4);
    let color_at = |x| {
        positions
            .iter()
            .zip(colors)
            .find(|(p, _)| p[0] == x)
            .unwrap()
            .1
    };
    assert!(color_at(32.0)[0] < color_at(31.0)[0]);
    assert_eq!(color_at(32.0)[3], 1.0);
}

#[test]
fn reordered_material_zero_uses_the_saved_world_definition() {
    let mut app = view_app(2, [0, 0], [32, 32]);
    let materials = vec!["noumena.base:basalt".into(), "noumena.base:air".into()];
    let reset = ServerMessage::WorldReset {
        content: noumena_sim::base_packages(&[]).unwrap().content_identity(),
        view: None,
        seed: 12,
        config: WorldConfig::default(),
        materials,
    };
    let key = coord(0, 2);
    deliver(
        &mut app,
        vec![
            reset,
            full(key, 2, Tile::new(MaterialIndex(0), Shape::Floor)),
        ],
    );
    let store = app.world().resource::<SliceStore>();
    let mesh = terrain_mesh(store, key, 2).unwrap();
    let expected = Color::srgb_u8(70, 72, 78).to_linear().to_f32_array();
    assert_eq!(colors(&mesh)[0], expected);
}

#[test]
fn water_on_open_tiles_builds_only_a_liquid_mesh() {
    let mut app = view_app(2, [0, 0], [32, 32]);
    let key = coord(0, 2);
    deliver(
        &mut app,
        vec![sparse(key, 2, 0, open().with_liquid(LiquidKind::Water, 7))],
    );
    let store = app.world().resource::<SliceStore>();
    assert!(terrain_mesh(store, key, 2).is_none());
    let liquid = liquid_mesh(store, key, 2).unwrap();
    assert_eq!(liquid.count_vertices(), 4);
    let [r, g, b, a] = colors(&liquid)[0];
    assert!(b > g && g > r);
    assert_eq!(a, 230.0 / 255.0);
}

pub(super) fn colors(mesh: &Mesh) -> &[[f32; 4]] {
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("missing vertex colors");
    };
    colors
}
