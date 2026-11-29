//! Native UI for starting, saving, and loading a world.

pub mod actions;
mod screen;
mod widgets;

use std::path::PathBuf;

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use noumena_server::ServerMessage;

use crate::camera::CameraUpdate;
use crate::render::{AcceptedWorld, RenderReceipt};
use crate::{LocalServerPoll, ServerMessages};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputFocus>()
            .init_resource::<MenuState>()
            .add_systems(Startup, screen::setup)
            .add_systems(
                Update,
                (receive_results, toggle_with_escape, screen::update)
                    .chain()
                    .after(LocalServerPoll)
                    .after(RenderReceipt)
                    .before(CameraUpdate),
            );
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    Closed,
    #[default]
    Main,
    Load,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pending {
    New(u64),
    Save,
    Load,
}

#[derive(Resource, Default)]
pub(crate) struct MenuState {
    page: Page,
    pending: Option<Pending>,
    notice: String,
    files: Vec<PathBuf>,
    selected: usize,
    progress: Option<(u32, u32)>,
}

impl MenuState {
    pub(crate) fn captures_input(&self) -> bool {
        self.page != Page::Closed
    }

    fn toggle(&mut self) {
        self.page = if self.captures_input() {
            Page::Closed
        } else {
            Page::Main
        };
    }

    fn finish(&mut self, notice: String) {
        self.pending = None;
        self.notice = notice;
    }
}

fn toggle_with_escape(keys: Res<ButtonInput<KeyCode>>, mut menu: ResMut<MenuState>) {
    if keys.just_pressed(KeyCode::Escape) {
        menu.toggle();
    }
}

fn receive_results(
    messages: Res<ServerMessages>,
    accepted: Res<AcceptedWorld>,
    mut menu: ResMut<MenuState>,
) {
    for message in &messages.0 {
        match message {
            ServerMessage::WorldReset { seed, .. } if menu.pending == Some(Pending::New(*seed)) => {
                if accepted.is_changed()
                    && accepted.0.as_ref().is_some_and(|world| world.seed == *seed)
                {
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
                    Err(error) => {
                        format!("Could not save. Check the save directory and try again. {error}")
                    }
                };
                menu.finish(notice);
            }
            ServerMessage::LoadProgress { loaded, total } => {
                menu.progress = Some((*loaded, *total));
                menu.notice = format!("Loading... {loaded} of {total} indexed chunks read.");
            }
            ServerMessage::LoadResult(Ok(())) => {
                if accepted.is_changed() {
                    menu.page = Page::Closed;
                    let notice = match menu.progress.take() {
                        Some((loaded, total)) if loaded < total => format!(
                            "Loaded. Read {loaded} of {total} indexed chunks. More load as needed."
                        ),
                        _ => "World loaded.".into(),
                    };
                    menu.finish(notice);
                } else {
                    menu.finish(
                        "The save's materials could not be displayed. Select another save.".into(),
                    );
                }
            }
            ServerMessage::LoadResult(Err(error)) => {
                menu.progress = None;
                menu.finish(format!(
                    "Could not load. Select another save or retry. {error}"
                ));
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
