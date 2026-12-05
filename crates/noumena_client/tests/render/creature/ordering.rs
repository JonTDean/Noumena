use super::*;
use bevy::input::{ButtonState, InputPlugin, mouse::MouseButtonInput};
use bevy::window::{PrimaryWindow, WindowResolution};
use noumena_client::render::slices::SliceStore;
use noumena_client::{HudPlugin, camera::CameraPlugin, request_mod_reload};
use noumena_world::ChunkCoord;
use std::{
    path::Path,
    time::{Duration, Instant},
};

struct Fixture {
    app: App,
    dir: tempfile::TempDir,
    fox: IVec3,
    id: u64,
    window: Entity,
}

impl Fixture {
    fn new() -> Self {
        let mut config = ServerConfig {
            speed: SimSpeed::Paused,
            ..default()
        };
        let base = build_fresh_server_app(&config).unwrap();
        let animals = base.world().resource::<EcologyState>();
        let fox = animals.animals().values().next().unwrap().position;
        let id = animals.last_id() + 1;
        let dir = tempfile::tempdir().unwrap();
        package::install(dir.path(), fox, id);
        config.mod_paths.push(dir.path().into());
        let mut colony = build_fresh_server_app(&config).unwrap();
        let save = dir.path().join("colony");
        noumena_server::save_world(colony.world_mut(), &save, fox).unwrap();
        let initial = dir.path().join("initial");
        noumena_server::save_world(colony.world_mut(), &initial, fox + IVec3::X).unwrap();
        config.startup_save = Some(initial);
        let mut app = build_client_app(ClientMode::Headless, config);
        app.add_plugins((InputPlugin, RenderPlugin, CameraPlugin, HudPlugin));
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(640, 320),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        until(&mut app, |msgs| {
            msgs.iter().any(|m| matches!(m, ServerMessage::EcologyPage(p) if p.occupants.iter().any(|e| e.id == id)))
        });
        assert!(has_quad(&mut app, fox, [1., 0., 1., 1.]));
        Self {
            app,
            fox,
            id,
            dir,
            window,
        }
    }

    fn stage_b(&mut self) {
        package::change_client(self.dir.path(), self.id);
        request_mod_reload(self.app.world_mut()).unwrap();
    }

    fn assert_red_guest(&mut self) {
        self.app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state: ButtonState::Pressed,
            window: self.window,
        });
        self.app.update();
        assert!(has_quad(&mut self.app, self.fox, [1., 0., 0., 1.]));
    }
}

// A subsequently published save proves the server handled every preceding command. Keep the
// client unpolled until then so the notifications reach receipt in one deterministic batch.
fn drain_after_commands(app: &mut App, barrier: &Path) {
    send(app, ClientMessage::Save(barrier.into()));
    let started = Instant::now();
    while !barrier.is_file() {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "server did not reach the save barrier"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    app.update();
}

#[test]
fn load_then_staged_reload_in_one_drain_keeps_camera_hud_and_resubscribes() {
    let mut f = Fixture::new();
    send(&f.app, ClientMessage::Load(f.dir.path().join("colony")));
    f.stage_b();
    drain_after_commands(&mut f.app, &f.dir.path().join("barrier"));
    let world = f.app.world_mut();
    let messages = &world.resource::<ServerMessages>().0;
    let reset = messages.iter().position(|m| matches!(m, ServerMessage::WorldReset { view: Some(at), seed: 0, .. } if at == &f.fox)).unwrap();
    let reload = messages
        .iter()
        .position(|m| matches!(m, ServerMessage::ReloadResult { result: Ok(_), .. }))
        .unwrap();
    assert!(reset < reload);
    let hud = world.query::<&Text>().single(world).unwrap();
    assert!(
        hud.0.contains("seed 0") && hud.0.contains("Reloaded packages"),
        "{}",
        hud.0
    );
    assert_eq!(
        world
            .query_filtered::<&Transform, With<Camera2d>>()
            .single(world)
            .unwrap()
            .translation
            .xy(),
        Vec2::new(f.fox.x as f32, -f.fox.y as f32)
    );
    until(&mut f.app, |msgs| {
        msgs.iter().any(|m| matches!(m, ServerMessage::EcologyPage(p) if p.occupants.iter().any(|e| e.id == f.id)))
    });
    assert!(
        f.app
            .world()
            .resource::<SliceStore>()
            .tiles(ChunkCoord::of(f.fox), f.fox.z)
            .is_some()
    );
    f.assert_red_guest();
}

#[test]
fn unrelated_rejection_before_staged_reload_retains_guest_and_subscription() {
    let mut f = Fixture::new();
    let direct = noumena_server::ReloadRequestId::allocate();
    send(
        &f.app,
        ClientMessage::ReloadMods {
            request: direct,
            expected_content: 0,
            refresh_view: false,
        },
    );
    f.stage_b();
    drain_after_commands(&mut f.app, &f.dir.path().join("barrier"));
    let messages = &f.app.world().resource::<ServerMessages>().0;
    let replies: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            ServerMessage::ReloadResult {
                request, result, ..
            } => Some((*request, result.is_ok())),
            _ => None,
        })
        .collect();
    assert!(matches!(replies.as_slice(), [(a, false), (b, true)] if *a == direct && a != b));
    assert!(
        !messages
            .iter()
            .any(|m| matches!(m, ServerMessage::WorldReset { .. }))
    );
    assert!(
        f.app
            .world()
            .resource::<SliceStore>()
            .tiles(ChunkCoord::of(f.fox), f.fox.z)
            .is_some()
    );
    f.assert_red_guest();
}

#[test]
fn rejection_of_own_staged_reload_allows_retry() {
    let mut f = Fixture::new();
    let path = f.dir.path().join("body.toml");
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{original}\n")).unwrap();
    request_mod_reload(f.app.world_mut()).unwrap();
    until(&mut f.app, |msgs| {
        msgs.iter()
            .any(|m| matches!(m, ServerMessage::ReloadResult { result: Err(_), .. }))
    });
    std::fs::write(path, original).unwrap();
    f.stage_b();
    until(&mut f.app, |msgs| {
        msgs.iter()
            .any(|m| matches!(m, ServerMessage::ReloadResult { result: Ok(_), .. }))
    });
    f.assert_red_guest();
}
