//! Seed parsing and save locations shared by the menu and CLI.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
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

use super::MenuState;

#[derive(Component, Clone, Copy)]
pub(super) enum Action {
    Toggle,
    Quit,
}

pub(super) fn activate(
    event: On<Activate>,
    actions: Query<&Action>,
    mut menu: ResMut<MenuState>,
    mut exit: MessageWriter<AppExit>,
) {
    match actions.get(event.entity) {
        Ok(Action::Toggle) => menu.toggle(),
        Ok(Action::Quit) => {
            exit.write(AppExit::Success);
        }
        Err(_) => {}
    }
}
