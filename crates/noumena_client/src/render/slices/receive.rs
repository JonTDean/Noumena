use super::*;
use crate::render::life::presentation::{ClientMods, Presentation};
use crate::{ClientModStatus, LocalServerHandle};
use bevy::ecs::system::SystemParam;
use noumena_server::ClientMessage;

#[derive(SystemParam)]
pub(in crate::render) struct SliceReceipt<'w> {
    view: Res<'w, RenderView>,
    store: ResMut<'w, SliceStore>,
    accepted: ResMut<'w, AcceptedWorld>,
    life: ResMut<'w, LifeStore>,
}

pub(in crate::render) fn receive_slices(
    mut messages: ResMut<ServerMessages>,
    mut mods: ResMut<ClientMods>,
    mut status: ResMut<ClientModStatus>,
    mut renderer: Option<SliceReceipt>,
    server: Option<Res<LocalServerHandle>>,
) {
    if messages.0.is_empty() || !messages.is_changed() {
        return;
    }
    let mut needs_baseline = false;
    let received = std::mem::take(&mut messages.0);
    messages.0.reserve(received.len());
    for message in received {
        match mods.admit(&message, status.reborrow()) {
            Ok(false) => continue,
            Err(error) => {
                status.0.clone_from(&error);
                if let Some(render) = &mut renderer {
                    render.invalidate();
                }
                if matches!(message, ServerMessage::WorldReset { .. }) {
                    messages.0.push(ServerMessage::CommandRejected(error));
                }
                needs_baseline = false;
            }
            Ok(true) => {
                match &message {
                    ServerMessage::WorldReset { .. } => needs_baseline = false,
                    ServerMessage::ReloadResult {
                        result: Ok(_),
                        baseline_follows,
                        ..
                    } if !mods.view_ready() => needs_baseline = !baseline_follows,
                    _ => {}
                }
                if let Some(render) = &mut renderer
                    && let Some(catalog) = mods.current()
                {
                    render.apply(&message, catalog, status.reborrow());
                }
            }
        }
        messages.0.push(message);
    }
    if needs_baseline
        && let Some(server) = server
        && server.send(ClientMessage::RefreshView).is_err()
    {
        status.0 = "Server disconnected before the view could be refreshed".into();
    }
}

impl SliceReceipt<'_> {
    fn invalidate(&mut self) {
        self.life.reset();
        self.store.slices.clear();
        self.store.generation = self.store.generation.wrapping_add(1);
        self.store.accept_slices = false;
        self.accepted.0 = None;
    }

    fn apply(
        &mut self,
        message: &ServerMessage,
        catalog: &Presentation,
        mut status: Mut<ClientModStatus>,
    ) {
        match message {
            ServerMessage::WorldReset {
                seed,
                config,
                materials,
                view,
                ..
            } => {
                if self.store.reset(materials, &catalog.materials) {
                    self.life.reset();
                    self.accepted.0 = Some(WorldAnnouncement {
                        seed: *seed,
                        config: config.clone(),
                        saved_view: *view,
                    });
                }
            }
            ServerMessage::ReloadResult { result: Ok(_), .. } => self.life.redraw(),
            ServerMessage::EcologyPage(page)
                if self.store.accept_slices
                    && self.view.contains(page.coord, page.level)
                    && self.store.tiles(page.coord, page.level).is_some() =>
            {
                if let Err(error) = catalog.validate(page) {
                    status.0 = error;
                    self.life.partial_reset();
                } else {
                    self.life.receive(page);
                }
            }
            ServerMessage::ChunkSlice {
                coord,
                level,
                tiles,
            } if self.store.accept_slices && self.view.contains(*coord, *level) => {
                let key = (*coord, *level);
                if self.store.replace(key, tiles) {
                    self.life.begin_subscription(key);
                }
            }
            ServerMessage::SliceDelta {
                coord,
                level,
                changes,
            } if self.store.accept_slices && self.view.contains(*coord, *level) => {
                self.store.patch((*coord, *level), changes);
            }
            _ => {}
        }
    }
}
