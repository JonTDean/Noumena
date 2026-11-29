use super::*;

#[test]
fn off_center_saved_view_validates_only_clipped_visible_inputs() {
    for (axis, anchor, visible, outside) in [
        (0, 127, 160, 32),
        (0, 31, 64, 96),
        (0, 319, 256, 224),
        (1, 127, 160, 32),
    ] {
        let mut view = IVec3::new(48, 48, 40);
        view[axis] = anchor;
        for (offset, required) in [(visible, true), (outside, false)] {
            let mut cold = view;
            cold[axis] = offset;
            let (_dir, path) = fixture_view(false, true, cold, view);
            let mut server = Server::new(&config());
            server.send(ClientMessage::SetSpeed(SimSpeed::X1));
            server.send(ClientMessage::SetSpeed(SimSpeed::Paused));
            let before = status(&mut server.app);
            let messages = server.send(ClientMessage::Load(path));
            if required {
                assert!(
                    messages
                        .iter()
                        .any(|m| matches!(m, ServerMessage::LoadResult(Err(_)))),
                    "visible chunk at {cold}, anchor={view}"
                );
                assert_eq!(status(&mut server.app), before);
            } else {
                assert!(
                    messages
                        .iter()
                        .any(|m| matches!(m, ServerMessage::LoadResult(Ok(())))),
                    "outside chunk at {cold}, anchor={view}"
                );
                let deferred = server.send(ClientMessage::ViewRegion {
                    min: cold,
                    max: cold + IVec3::ONE,
                });
                assert!(
                    deferred
                        .iter()
                        .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
                );
            }
        }
    }
}
