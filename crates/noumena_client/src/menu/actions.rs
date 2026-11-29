//! Seed parsing and save locations shared by the menu and CLI.

use std::path::PathBuf;

use directories::ProjectDirs;
use xxhash_rust::xxh3::xxh3_64;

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

use std::fs;

use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use noumena_server::ClientMessage;
use noumena_world::WorldConfig;

use super::{MenuState, Page, Pending};
use crate::LocalServerHandle;
use crate::render::AcceptedWorld;

#[derive(Component, Clone, Copy)]
pub(super) enum Action {
    Toggle,
    New,
    Save,
    Browse,
    Back,
    Previous,
    Next,
    Load,
    Quit,
}

#[derive(Component, PartialEq, Eq)]
pub(super) enum Field {
    Seed,
    Filename,
}

pub(super) fn activate(
    event: On<Activate>,
    actions: Query<&Action>,
    fields: Query<(&Field, &EditableText)>,
    accepted: Res<AcceptedWorld>,
    server: Res<LocalServerHandle>,
    mut menu: ResMut<MenuState>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(action) = actions.get(event.entity) else {
        return;
    };
    let operation = match action {
        Action::Toggle => {
            menu.toggle();
            return;
        }
        Action::Quit => {
            exit.write(AppExit::Success);
            return;
        }
        Action::Back => {
            menu.page = Page::Main;
            return;
        }
        _ if menu.pending.is_some() => return,
        Action::Browse => {
            match list_saves() {
                Ok(files) => {
                    menu.page = Page::Load;
                    menu.selected = 0;
                    menu.notice.clear();
                    menu.files = files;
                }
                Err(error) => menu.notice = error,
            }
            return;
        }
        Action::Previous | Action::Next => {
            let count = menu.files.len();
            if count != 0 {
                menu.selected = match action {
                    Action::Previous => (menu.selected + count - 1) % count,
                    _ => (menu.selected + 1) % count,
                };
            }
            return;
        }
        Action::New => {
            let seed_text = field_value(&fields, Field::Seed);
            if seed_text.trim().is_empty() {
                menu.notice = "Enter a number or text for the world seed.".into();
                return;
            }
            let seed = seed_from_text(&seed_text);
            Ok((
                Pending::New(seed),
                ClientMessage::NewWorld {
                    seed,
                    config: WorldConfig::default(),
                },
                "Creating world...",
            ))
        }
        Action::Save => {
            let name = field_value(&fields, Field::Filename);
            save_path(&name).and_then(|path| {
                if let Some(dir) = path.parent() {
                    fs::create_dir_all(dir)
                        .map_err(|error| format!("Could not create the save directory. {error}"))?;
                }
                Ok((Pending::Save, ClientMessage::Save(path), "Saving world..."))
            })
        }
        Action::Load => {
            let Some(path) = menu.files.get(menu.selected).cloned() else {
                menu.notice = "No saves found. Save a world first.".into();
                return;
            };
            if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
                menu.notice = "That save is unavailable. Reopen Load to refresh the list.".into();
                return;
            }
            Ok((
                Pending::Load {
                    reset_accepted: false,
                },
                ClientMessage::Load(path),
                "Opening save...",
            ))
        }
    };
    match operation {
        Ok((_, _, _)) if accepted.0.is_none() => {
            menu.notice = "The initial world is starting. Try again when it is ready.".into();
        }
        Ok((pending, message, notice)) => {
            if server.send(message).is_ok() {
                menu.pending = Some(pending);
                menu.progress = None;
                menu.notice = notice.into();
            } else {
                menu.notice = "The local server disconnected. Restart Noumena to reconnect.".into();
            }
        }
        Err(error) => menu.notice = error,
    }
}

fn field_value(fields: &Query<(&Field, &EditableText)>, kind: Field) -> String {
    fields
        .iter()
        .find_map(|(field, text)| (*field == kind).then(|| text.value().to_string()))
        .unwrap_or_default()
}

fn list_saves() -> Result<Vec<PathBuf>, String> {
    let directory = saves_dir()?;
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "Could not list saves in {}. {error}",
                directory.display()
            ));
        }
    };
    let mut saves = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not read a save entry. {error}"))?;
        let kind = entry
            .file_type()
            .map_err(|error| format!("Could not inspect a save entry. {error}"))?;
        let path = entry.path();
        if kind.is_file() && path.extension().is_some_and(|ext| ext == "nsave") {
            saves.push(path);
        }
    }
    saves.sort();
    Ok(saves)
}
