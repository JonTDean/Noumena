//! Vertex colours and one-unit tile geometry for the slice layers.

use bevy::{
    asset::RenderAssetUsages,
    color::ColorToComponents,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord, LiquidKind, Shape};

use super::SliceStore;
use crate::render::{
    shade::{drop_edges, ground_heights, hillshade, liquid_color, tile_color},
    world_to_render,
};

const SIDE: usize = CHUNK_SIZE_XY as usize;
const EDGE_WIDTH: f32 = 1.0 / 16.0;

#[must_use]
pub fn terrain_mesh(store: &SliceStore, coord: ChunkCoord, level: i32) -> Option<Mesh> {
    let tiles = store.tiles(coord, level)?;
    if tiles.iter().all(|&tile| tile.shape() == Shape::Open) {
        return None;
    }
    // Reuse heights for the whole 32 × 32 slice and its one-tile border.
    let origin = coord.origin();
    let stack = store.stack(level);
    let heights: [[_; SIDE + 2]; SIDE + 2] = std::array::from_fn(|y| {
        std::array::from_fn(|x| {
            ground_heights(
                &stack,
                origin.x.saturating_add(x as i32 - 1),
                origin.y.saturating_add(y as i32 - 1),
            )
        })
    });
    let mut mesh = Geometry::default();
    for (index, tile) in tiles.iter().enumerate() {
        if tile.shape() == Shape::Open {
            continue;
        }
        let x = index % SIDE;
        let y = index / SIDE;
        let nearby = std::array::from_fn(|dy| std::array::from_fn(|dx| heights[y + dy][x + dx]));
        let base = store.colors[usize::from(tile.material().0)];
        mesh.terrain_tile(x as f32, y as f32, base, nearby);
    }
    mesh.finish()
}

#[must_use]
pub fn liquid_mesh(store: &SliceStore, coord: ChunkCoord, level: i32) -> Option<Mesh> {
    let mut mesh = Geometry::default();
    for (index, tile) in store.tiles(coord, level)?.iter().enumerate() {
        let depth = tile.liquid_depth();
        if depth > 0 && tile.liquid_kind() == LiquidKind::Water {
            let x = (index % SIDE) as f32;
            let y = (index / SIDE) as f32;
            mesh.quad([x, y, x + 1.0, y + 1.0], liquid_color(depth));
        }
    }
    mesh.finish()
}

#[derive(Default)]
struct Geometry {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Geometry {
    fn terrain_tile(&mut self, x: f32, y: f32, base: [u8; 3], heights: [[Option<i32>; 3]; 3]) {
        let shade = hillshade(heights);
        let edges = drop_edges(heights);
        let [north, east, south, west] = edges.map(|edge| f32::from(u8::from(edge)) * EDGE_WIDTH);
        let right = x + 1.0;
        let bottom = y + 1.0;
        let [left_inner, top_inner, right_inner, bottom_inner] =
            [x + west, y + north, right - east, bottom - south];
        self.quad(
            [left_inner, top_inner, right_inner, bottom_inner],
            tile_color(base, shade, [false; 4]),
        );
        let edge = tile_color(base, shade, edges);
        self.quad([x, y, right, top_inner], edge);
        self.quad([right_inner, top_inner, right, bottom_inner], edge);
        self.quad([x, bottom_inner, right, bottom], edge);
        self.quad([x, top_inner, left_inner, bottom_inner], edge);
    }

    fn quad(&mut self, [left, top, right, bottom]: [f32; 4], [r, g, b, a]: [u8; 4]) {
        if left == right || top == bottom {
            return;
        }
        let first = self.positions.len() as u32;
        self.positions.extend(
            [(left, bottom), (right, bottom), (right, top), (left, top)]
                .map(|(x, y)| world_to_render(Vec2::new(x, y)).extend(0.0).to_array()),
        );
        let color = Color::srgba_u8(r, g, b, a).to_linear().to_f32_array();
        self.colors.extend([color; 4]);
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|index| first + index));
    }

    fn finish(self) -> Option<Mesh> {
        (!self.positions.is_empty()).then(|| {
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
        })
    }
}
