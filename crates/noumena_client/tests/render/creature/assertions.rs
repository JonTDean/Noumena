use super::*;
use bevy::mesh::VertexAttributeValues;
use std::time::{Duration, Instant};
pub(super) fn send(app: &App, command: ClientMessage) {
    app.world()
        .resource::<LocalServerHandle>()
        .send(command)
        .unwrap();
}

pub(super) fn until(app: &mut App, condition: impl Fn(&[ServerMessage]) -> bool) {
    let started = Instant::now();
    loop {
        app.update();
        let messages = &app.world().resource::<ServerMessages>().0;
        for message in messages {
            if let ServerMessage::CommandRejected(reason) = message {
                panic!("server refused: {reason}");
            }
        }
        if condition(messages) {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "timed out: {messages:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn has_quad(client: &mut App, position: IVec3, color: [f32; 4]) -> bool {
    let world = client.world_mut();
    let mut batches = world.query_filtered::<&Mesh2d, With<LifeBatch>>();
    let meshes = world.resource::<Assets<Mesh>>();
    batches.iter(world).any(|handle| {
        let mesh = meshes.get(handle.id()).unwrap();
        let Some(VertexAttributeValues::Float32x4(rgba)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            return false;
        };
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return false;
        };
        let size = noumena_world::CHUNK_SIZE_XY;
        let (x, y) = (
            position.x.rem_euclid(size) as f32,
            position.y.rem_euclid(size) as f32,
        );
        let expected = [
            [x + 0.1, -(y + 0.9), 0.],
            [x + 0.8, -(y + 0.9), 0.],
            [x + 0.8, -(y + 0.2), 0.],
            [x + 0.1, -(y + 0.2), 0.],
        ];
        let actual: Vec<_> = points
            .iter()
            .zip(rgba)
            .filter_map(|(p, c)| (*c == color).then_some(*p))
            .collect();
        actual == expected
    })
}
