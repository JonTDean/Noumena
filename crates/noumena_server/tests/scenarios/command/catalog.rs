use noumena_server::ServerMessage;

#[test]
fn unseeded_protocol_requires_external_packages_to_be_mounted_first() {
    use noumena_server::{add_protocol, build_fresh_server_app, build_server_app};
    use std::sync::mpsc;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("package.toml"),
        "id='a.early'\napi={major=0,minor=1}\nversion='1.0.0'\ndata=['event.toml']",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("event.toml"),
        "[[definitions]]\nid='a.early:event'\nkind='event'",
    )
    .unwrap();
    let mut config = super::support::config();
    config.mod_paths.push(dir.path().into());
    config.speed = noumena_sim::SimSpeed::X1;
    for mounted in [false, true] {
        let mut app = if mounted {
            build_fresh_server_app(&config).unwrap()
        } else {
            build_server_app(&config)
        };
        let (_command, input) = mpsc::channel();
        let (output, replies) = mpsc::channel();
        add_protocol(&mut app, input, output);
        app.update();
        let messages: Vec<_> = replies.try_iter().collect();
        if mounted {
            let set = app.world().resource::<noumena_sim::ModRuntime>().packages();
            assert!(set.registry().id("a.early:event").is_some());
            assert!(
                matches!(messages.first(), Some(ServerMessage::WorldReset { content, .. }) if *content == set.content_identity())
            );
        } else {
            assert!(
                matches!(messages.as_slice(), [ServerMessage::CommandRejected(e)] if e.contains("build_fresh_server_app") && e.contains("load")),
                "{messages:?}"
            );
        }
    }
}

#[cfg(debug_assertions)]
#[test]
fn reload_with_explicit_refresh_announces_its_following_baseline() {
    use noumena_server::{ClientMessage, ReloadRequestId, add_protocol, build_fresh_server_app};
    use std::sync::mpsc;
    let mut app = build_fresh_server_app(&super::support::config()).unwrap();
    let (command, input) = mpsc::channel();
    let (output, replies) = mpsc::channel();
    add_protocol(&mut app, input, output);
    let ServerMessage::WorldReset { content, .. } = replies.try_recv().unwrap() else {
        panic!("missing initial world");
    };
    let request = ReloadRequestId::allocate();
    command
        .send(ClientMessage::ReloadMods {
            request,
            expected_content: content,
            refresh_view: true,
        })
        .unwrap();
    app.update();
    assert!(
        matches!(replies.try_recv().unwrap(), ServerMessage::ReloadResult { request: id, result: Ok(done), baseline_follows: true } if id == request && done.content == content)
    );
    assert!(
        matches!(replies.try_recv().unwrap(), ServerMessage::WorldReset { content: actual, .. } if actual == content)
    );
}
