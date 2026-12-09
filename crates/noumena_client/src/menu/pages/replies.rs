//! Server reply processing for world creation, saving, loading, and rejections.

use bevy::prelude::*;
use noumena_server::ServerMessage;

use crate::ServerMessages;
use crate::menu::{MenuState, Page, Pending};
use crate::render::AcceptedWorld;

pub(crate) fn receive_results(
    messages: Res<ServerMessages>,
    accepted: Res<AcceptedWorld>,
    mut menu: ResMut<MenuState>,
) {
    for message in &messages.0 {
        match message {
            ServerMessage::WorldReset { seed, .. } if menu.pending == Some(Pending::New(*seed)) => {
                if accepted.is_changed() && accepted.0.as_ref().is_some_and(|w| w.seed == *seed) {
                    menu.page = Page::Closed;
                    menu.finish(format!("World {seed} created."));
                } else {
                    menu.finish(
                        "The new world's materials could not be displayed. Try another world."
                            .into(),
                    );
                }
            }
            ServerMessage::SaveResult(result) => {
                let notice = match result {
                    Ok(()) => "World saved.".into(),
                    Err(e) => {
                        format!("Could not save. Check the save directory and try again. {e}")
                    }
                };
                menu.finish(notice);
            }
            ServerMessage::WorldReset {
                seed,
                config,
                view: Some(view),
                ..
            } if matches!(menu.pending, Some(Pending::Load { .. })) => {
                let reset_accepted = accepted.is_changed()
                    && accepted.0.as_ref().is_some_and(|w| {
                        w.seed == *seed && w.config == *config && w.saved_view == Some(*view)
                    });
                menu.pending = Some(Pending::Load { reset_accepted });
            }
            ServerMessage::LoadProgress { loaded, total }
                if matches!(menu.pending, Some(Pending::Load { .. })) =>
            {
                menu.progress = Some((*loaded, *total));
                menu.notice = format!("Loading... {loaded} of {total} indexed chunks read.");
            }
            ServerMessage::LoadResult(result) => {
                let Some(Pending::Load { reset_accepted }) = menu.pending else {
                    continue;
                };
                let progress = menu.progress.take();
                let notice = match result {
                    Ok(()) if reset_accepted => {
                        menu.page = Page::Closed;
                        match progress {
                            Some((loaded, total)) if loaded < total => format!(
                                "Loaded. Read {loaded} of {total} indexed chunks. More load as needed."
                            ),
                            _ => "World loaded.".into(),
                        }
                    }
                    Ok(()) => {
                        "The save's materials could not be displayed. Select another save.".into()
                    }
                    Err(e) => format!("Could not load. Select another save or retry. {e}"),
                };
                menu.finish(notice);
            }
            ServerMessage::CommandRejected(error) => {
                if matches!(menu.pending, Some(Pending::New(_))) {
                    menu.pending = None;
                }
                menu.notice =
                    format!("{error} Open a save or start a new world if the problem persists.");
                if menu.page == Page::Closed {
                    menu.page = Page::Main;
                }
            }
            _ => {}
        }
    }
}
