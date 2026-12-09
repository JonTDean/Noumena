//! Vertex colours and one-unit tile geometry for the slice layers.

use bevy::{
    asset::RenderAssetUsages,
    color::ColorToComponents,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord, LiquidKind, Shape, Tile};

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
    TerrainHeights::sample(store, coord, level, tiles)?.mesh(tiles, &store.colors)
}

/// Heights from the slice and its one-tile border.
#[derive(PartialEq)]
pub(super) struct TerrainHeights([[Option<i32>; SIDE + 2]; SIDE + 2]);

impl TerrainHeights {
    pub(super) fn sample(
        store: &SliceStore,
        coord: ChunkCoord,
        level: i32,
        tiles: &[Tile],
    ) -> Option<Self> {
        if tiles.iter().all(|tile| tile.shape() == Shape::Open) {
            return None;
        }
        let origin = coord.origin();
        let stack = store.stack(level);
        Some(Self(std::array::from_fn(|y| {
            std::array::from_fn(|x| {
                ground_heights(
                    &stack,
                    origin.x.saturating_add(x as i32 - 1),
                    origin.y.saturating_add(y as i32 - 1),
                )
            })
        })))
    }

    pub(super) fn same_shading(&self, next: &Self, tiles: &[Tile]) -> bool {
        self == next
            || tiles.iter().enumerate().all(|(index, tile)| {
                tile.shape() == Shape::Open
                    || self.neighbourhood(index) == next.neighbourhood(index)
            })
    }

    pub(super) fn mesh(&self, tiles: &[Tile], colors: &[[u8; 3]]) -> Option<Mesh> {
        self.mesh_shaded(tiles, colors, true)
    }

    pub(super) fn mesh_shaded(
        &self,
        tiles: &[Tile],
        colors: &[[u8; 3]],
        hillshade_on: bool,
    ) -> Option<Mesh> {
        let mut mesh = Geometry::default();
        for (index, tile) in tiles.iter().enumerate() {
            if tile.shape() == Shape::Open {
                continue;
            }
            let base = colors[usize::from(tile.material().0)];
            mesh.terrain_tile(
                (index % SIDE) as f32,
                (index / SIDE) as f32,
                base,
                self.neighbourhood(index),
                hillshade_on,
            );
        }
        mesh.finish()
    }

    fn neighbourhood(&self, index: usize) -> [[Option<i32>; 3]; 3] {
        let x = index % SIDE;
        let y = index / SIDE;
        let centre = self.0[y + 1][x + 1];
        std::array::from_fn(|dy| std::array::from_fn(|dx| self.0[y + dy][x + dx].or(centre)))
    }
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
pub(in crate::render) struct Geometry {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Geometry {
    fn terrain_tile(
        &mut self,
        x: f32,
        y: f32,
        base: [u8; 3],
        heights: [[Option<i32>; 3]; 3],
        hillshade_on: bool,
    ) {
        let shade = if hillshade_on {
            hillshade(heights)
        } else {
            1.0
        };
        let edges = if hillshade_on {
            drop_edges(heights)
        } else {
            [false; 4]
        };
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

    pub(in crate::render) fn quad(
        &mut self,
        [left, top, right, bottom]: [f32; 4],
        [r, g, b, a]: [u8; 4],
    ) {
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

    pub(in crate::render) fn finish(self) -> Option<Mesh> {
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
