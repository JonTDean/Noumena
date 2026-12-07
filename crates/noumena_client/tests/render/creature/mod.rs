mod assertions;
#[cfg(debug_assertions)]
mod ordering;
use assertions::*;
mod package;
use bevy::prelude::*;
use noumena_client::{
    ClientMode, LocalServerHandle, ServerMessages, build_client_app,
    render::{LifeBatch, RenderPlugin, RenderView},
};
use noumena_server::{
    ClientMessage, ServerConfig, ServerMessage, build_fresh_server_app, build_server_app,
    load_world,
};
use noumena_sim::{SimSpeed, ecology::EcologyState};

#[test]
fn external_creature_runs_displays_and_restores_with_its_package_geometry() {
    let mut config = ServerConfig {
        speed: SimSpeed::Paused,
        ..default()
    };
    let base = build_fresh_server_app(&config).unwrap();
    let ecology = base.world().resource::<EcologyState>();
    let position = ecology.animals().values().next().unwrap().position;
    let dir = tempfile::tempdir().unwrap();
    let (species, appearance) = package::install(dir.path(), position, ecology.last_id() + 1);
    assert!(species > 255 && appearance > 255);
    config.mod_paths.push(dir.path().into());
    let mut client = build_client_app(ClientMode::Headless, config.clone());
    client.add_plugins(RenderPlugin);
    let path = dir.path().join("colony");
    send(&client, ClientMessage::SetSpeed(SimSpeed::X1));
    until(&mut client, |msgs| {
        msgs.iter()
            .any(|m| matches!(m, ServerMessage::Status(s) if s.tick >= 6))
    });
    send(&client, ClientMessage::SetSpeed(SimSpeed::Paused));
    send(&client, ClientMessage::Save(path.clone()));
    until(&mut client, |msgs| {
        msgs.iter()
            .any(|m| matches!(m, ServerMessage::SaveResult(Ok(()))))
    });
    let mut restored = build_server_app(&config);
    load_world(restored.world_mut(), &path).unwrap();
    assert_eq!(
        restored
            .world()
            .resource::<noumena_sim::ModRuntime>()
            .state()
            .package("z.fauna"),
        Some(&b"private marker"[..])
    );
    let state = restored.world().resource::<EcologyState>();
    let (&id, fox) = state
        .animals()
        .iter()
        .find(|(_, record)| record.species.0 == species)
        .unwrap();
    assert!(fox.age_ticks > 27 && fox.last_accounted > 0);
    let position = fox.position;
    let render_view = RenderView {
        level: position.z,
        min: position.xy(),
        max: position.xy() + IVec2::ONE,
    };
    let view = ClientMessage::ViewRegion {
        min: position,
        max: position + IVec3::ONE,
    };
    for loading in [false, true] {
        if loading {
            // An additive package sorts before every saved definition. Loading retains the
            // saved fox ID, while this client's fresh catalog assigns its public rank one later.
            let earlier = dir.path().join("earlier");
            std::fs::create_dir(&earlier).unwrap();
            std::fs::write(
                earlier.join("package.toml"),
                "id='a.early'\napi={major=0,minor=1}\nversion='1.0.0'\ndata=['event.toml']",
            )
            .unwrap();
            std::fs::write(
                earlier.join("event.toml"),
                "[[definitions]]\nid='a.early:event'\nkind='event'",
            )
            .unwrap();
            config.mod_paths.push(earlier);
            // The original test guest encodes IDs from the first graph and therefore cannot
            // initialize in this different fresh registry. Load the saved world at startup.
            config.startup_save = Some(path.clone());
            client = build_client_app(ClientMode::Headless, config.clone());
            client.add_plugins(RenderPlugin);
            until(&mut client, |msgs| {
                msgs.iter()
                    .any(|m| matches!(m, ServerMessage::WorldReset { .. }))
            });
        }
        *client.world_mut().resource_mut::<RenderView>() = render_view;
        send(&client, view.clone());
        until(&mut client, |msgs| {
            msgs.iter().any(|m| matches!(m, ServerMessage::EcologyPage(p) if p.occupants.iter().any(|e| e.id == id && e.species == species + u32::from(loading) && e.appearance == appearance + u32::from(loading))))
        });
        assert!(
            has_quad(&mut client, position, [1., 0., 1., 1.]),
            "the external fox's magenta quad must reach the native mesh"
        );
        client.init_resource::<ButtonInput<MouseButton>>();
        client
            .world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        client.update();
        assert!(
            has_quad(
                &mut client,
                position,
                if loading && cfg!(debug_assertions) {
                    [1., 0., 0., 1.]
                } else {
                    [0., 0., 1., 1.]
                }
            ),
            "the isolated client guest must receive the click and public instance"
        );
        {
            let mut buttons = client
                .world_mut()
                .resource_mut::<ButtonInput<MouseButton>>();
            buttons.clear();
            buttons.press(MouseButton::Right);
        }
        client.update();
        assert!(
            has_quad(&mut client, position, [1., 0., 1., 1.]),
            "invalid guest draw must retain package geometry"
        );
        assert!(
            client
                .world()
                .resource::<noumena_client::ClientModStatus>()
                .0
                .contains("appearance")
        );
        if !loading && cfg!(debug_assertions) {
            let wasm = dir.path().join("client.wasm");
            std::fs::write(&wasm, b"invalid component").unwrap();
            assert!(noumena_client::request_mod_reload(client.world_mut()).is_err());
            assert!(
                client
                    .world()
                    .resource::<noumena_client::ClientModStatus>()
                    .0
                    .contains("Reload rejected")
            );
            let mut buttons = client
                .world_mut()
                .resource_mut::<ButtonInput<MouseButton>>();
            buttons.reset_all();
            buttons.press(MouseButton::Left);
            client.update();
            assert!(
                has_quad(&mut client, position, [0., 0., 1., 1.]),
                "rejected client admission must retain the original guest"
            );
            package::change_client(dir.path(), id);
            noumena_client::request_mod_reload(client.world_mut()).unwrap();
            until(&mut client, |msgs| {
                msgs.iter()
                    .any(|m| matches!(m, ServerMessage::ReloadResult { result: Ok(_), .. }))
            });
            {
                let mut buttons = client
                    .world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>();
                buttons.reset_all();
                buttons.press(MouseButton::Left);
            }
            client.update();
            assert!(
                has_quad(&mut client, position, [1., 0., 0., 1.]),
                "the running client component was not replaced"
            );
            assertions::recover_mismatched_reply(&mut client, &config.mod_paths, view.clone(), id);
            assert!(has_quad(&mut client, position, [1., 0., 0., 1.]));
            send(&client, ClientMessage::Save(path.clone()));
            until(&mut client, |msgs| {
                msgs.iter()
                    .any(|m| matches!(m, ServerMessage::SaveResult(Ok(()))))
            });
        }
    }
}
