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

/// Simulate a successful out-of-band reload with identical code behavior and a new fingerprint.
pub(super) fn recover_mismatched_reply(
    app: &mut App,
    roots: &[std::path::PathBuf],
    view: ClientMessage,
    id: u64,
) {
    let wasm = roots[0].join("client.wasm");
    let mut code = std::fs::read(&wasm).unwrap();
    code.extend([0, 1, 0]); // valid empty custom section
    std::fs::write(wasm, code).unwrap();
    let content = noumena_sim::base_packages(roots)
        .unwrap()
        .content_identity();
    send(
        app,
        ClientMessage::ReloadMods {
            request: noumena_server::ReloadRequestId::allocate(),
            expected_content: content,
            refresh_view: false,
        },
    );
    until(app, |messages| {
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::ReloadResult { result: Ok(_), .. }))
    });
    assert!(
        app.world()
            .resource::<noumena_client::ClientModStatus>()
            .0
            .contains("package mismatch")
    );
    let world = app.world_mut();
    assert_eq!(world.query::<&LifeBatch>().iter(world).count(), 0);
    let ClientMessage::ViewRegion { min, .. } = &view else {
        panic!("expected the saved fox view")
    };
    assert!(
        world
            .resource::<noumena_client::render::slices::SliceStore>()
            .tiles(noumena_world::ChunkCoord::of(*min), min.z)
            .is_none(),
        "mismatch left stale terrain visible"
    );
    noumena_client::request_mod_reload(app.world_mut()).unwrap();
    until(app, |messages| {
        messages.iter().any(|m| matches!(m, ServerMessage::WorldReset { content: actual, .. } if content == *actual))
    });
    send(app, view);
    until(app, |messages| {
        messages.iter().any(|m| matches!(m, ServerMessage::EcologyPage(page) if page.occupants.iter().any(|e| e.id == id)))
    });
}
