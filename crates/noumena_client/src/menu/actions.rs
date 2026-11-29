//! World seed parsing and new-world menu commands.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use directories::ProjectDirs;
use noumena_server::ClientMessage;
use noumena_world::WorldConfig;
use xxhash_rust::xxh3::xxh3_64;

use super::{MenuState, Pending};
use crate::LocalServerHandle;
use crate::render::AcceptedWorld;

pub fn seed_from_text(text: &str) -> u64 {
    let text = text.trim();
    text.parse().unwrap_or_else(|_| xxh3_64(text.as_bytes()))
}

pub(super) fn saves_dir() -> Result<PathBuf, String> {
    ProjectDirs::from("org", "Noumena", "noumena")
        .map(|dirs| dirs.data_dir().join("saves"))
        .ok_or_else(|| "The operating system did not provide a user data directory.".into())
}

/// Resolve a plain save filename under the platform's Noumena data directory.
pub fn save_path(name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    let stem = name.strip_suffix(".nsave").unwrap_or(name);
    if matches!(stem, "" | "." | "..")
        || stem.ends_with(['.', ' '])
        || stem
            .chars()
            .any(|ch| ch.is_control() || "/\\:\"<>|?*".contains(ch))
    {
        return Err(
            "Enter a filename such as colony-1 without a directory or special characters.".into(),
        );
    }
    Ok(saves_dir()?.join(format!("{stem}.nsave")))
}

#[derive(Component, Clone, Copy)]
pub(super) enum Action {
    Toggle,
    New,
    Quit,
}

pub(super) fn activate(
    event: On<Activate>,
    actions: Query<&Action>,
    fields: Query<&EditableText>,
    accepted: Res<AcceptedWorld>,
    server: Res<LocalServerHandle>,
    mut menu: ResMut<MenuState>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(action) = actions.get(event.entity) else {
        return;
    };
    match action {
        Action::Toggle => menu.toggle(),
        Action::Quit => {
            exit.write(AppExit::Success);
        }
        Action::New => {
            if menu.pending.is_some() {
                return;
            }
            if accepted.0.is_none() {
                menu.notice = "The initial world is starting. Try again when it is ready.".into();
                return;
            }
            let text = fields
                .single()
                .map(|field| field.value().to_string())
                .unwrap_or_default();
            if text.trim().is_empty() {
                menu.notice = "Enter a number or text for the world seed.".into();
                return;
            }
            let seed = seed_from_text(&text);
            let message = ClientMessage::NewWorld {
                seed,
                config: WorldConfig::default(),
            };
            if server.send(message).is_ok() {
                menu.pending = Some(Pending::New(seed));
                menu.notice = "Creating world…".into();
            } else {
                menu.notice = "The local server disconnected. Restart Noumena to reconnect.".into();
            }
        }
    }
}
