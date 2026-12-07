use bevy::prelude::*;
use noumena_client::{
    ServerMessages,
    render::{RenderPlugin, RenderView},
};
use noumena_server::ServerMessage;
use noumena_world::{ChunkCoord, MaterialIndex, Shape, Tile};

pub fn view_app(level: i32, min: [i32; 2], max: [i32; 2]) -> App {
    let mut app = App::new();
    app.add_plugins(RenderPlugin).insert_resource(RenderView {
        level,
        min: IVec2::from_array(min),
        max: IVec2::from_array(max),
    });
    app
}

pub fn deliver(app: &mut App, messages: Vec<ServerMessage>) {
    app.world_mut().resource_mut::<ServerMessages>().0 = messages;
    app.update();
    app.world_mut().resource_mut::<ServerMessages>().0.clear();
}

pub fn coord(x: i32, level: i32) -> ChunkCoord {
    ChunkCoord::of(IVec3::new(x * 32, 0, level))
}

pub fn floor() -> Tile {
    Tile::new(MaterialIndex(1), Shape::Floor)
}

pub fn open() -> Tile {
    Tile::new(MaterialIndex(0), Shape::Open)
}

pub fn full(coord: ChunkCoord, level: i32, tile: Tile) -> ServerMessage {
    ServerMessage::ChunkSlice {
        coord,
        level,
        tiles: vec![tile.bits(); 1024],
    }
}

pub fn delta(coord: ChunkCoord, level: i32, changes: Vec<(u16, u32)>) -> ServerMessage {
    ServerMessage::SliceDelta {
        coord,
        level,
        changes,
    }
}

pub fn sparse(coord: ChunkCoord, level: i32, index: usize, tile: Tile) -> ServerMessage {
    let mut tiles = vec![open().bits(); 1024];
    tiles[index] = tile.bits();
    ServerMessage::ChunkSlice {
        coord,
        level,
        tiles,
    }
}
