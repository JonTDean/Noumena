use super::*;

pub(in crate::render) fn receive_slices(
    messages: Res<ServerMessages>,
    view: Res<RenderView>,
    mut store: ResMut<SliceStore>,
    mut accepted: ResMut<AcceptedWorld>,
    mut life: ResMut<LifeStore>,
    mut mods: ResMut<crate::render::life::presentation::ClientMods>,
    mut status: ResMut<crate::ClientModStatus>,
) {
    for message in &messages.0 {
        let content = match message {
            ServerMessage::WorldReset { content, .. } => Some(*content),
            ServerMessage::ReloadResult {
                result: Ok(done), ..
            } => Some(done.content),
            _ => None,
        };
        if let Some(content) = content
            && let Err(error) = mods.accept_content(content)
        {
            status.0 = error;
            life.reset();
            store.slices.clear();
            store.generation = store.generation.wrapping_add(1);
            store.accept_slices = false;
            accepted.0 = None;
            continue;
        }
        match message {
            ServerMessage::WorldReset {
                seed,
                config,
                materials,
                view,
                ..
            } => {
                if let Some(catalog) = mods.current()
                    && store.reset(materials, &catalog.materials)
                {
                    life.reset();
                    accepted.0 = Some(WorldAnnouncement {
                        seed: *seed,
                        config: config.clone(),
                        saved_view: *view,
                    });
                }
            }
            ServerMessage::ReloadResult { result: Ok(_), .. } => life.redraw(),
            ServerMessage::EcologyPage(page)
                if store.accept_slices
                    && view.contains(page.coord, page.level)
                    && store.tiles(page.coord, page.level).is_some() =>
            {
                if let Some(catalog) = mods.current() {
                    if let Err(error) = catalog.validate(page) {
                        status.0 = error;
                        life.partial_reset();
                    } else {
                        life.receive(page);
                    }
                }
            }
            ServerMessage::ChunkSlice {
                coord,
                level,
                tiles,
            } if store.accept_slices && view.contains(*coord, *level) => {
                let key = (*coord, *level);
                if store.replace(key, tiles) {
                    life.begin_subscription(key);
                }
            }
            ServerMessage::SliceDelta {
                coord,
                level,
                changes,
            } if store.accept_slices && view.contains(*coord, *level) => {
                store.patch((*coord, *level), changes);
            }
            _ => {}
        }
    }
}
