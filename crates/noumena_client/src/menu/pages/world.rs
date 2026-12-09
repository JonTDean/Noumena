//! World management, save-browser modal pages, and newest-first save metadata.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use bevy::prelude::*;

use super::PageSection;
use crate::menu::actions::{Action, Field};
use crate::menu::debug::actions::DebugAction;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeText};
use crate::menu::widgets::{
    ButtonVisual, column, ledger_header, ledger_row, row, spawn_debug_btn, spawn_input,
    spawn_nav_btn, text_bundle,
};

#[derive(Component)]
pub(crate) struct LoadSelectionText;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveSummary {
    pub path: PathBuf,
    pub name: String,
    pub size_kb: u64,
    pub modified: Option<SystemTime>,
}

pub(crate) fn spawn_world_page(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((column(8), PageSection::World))
        .with_children(|world| {
            world.spawn(column(4)).with_children(|h| {
                h.spawn(text_bundle("ACTIVE EXPEDITION", 11.0, ThemeText::Accent, FontRole::Mono, p));
                h.spawn(text_bundle("WORLD SESSION", 26.0, ThemeText::Primary, FontRole::Display, p));
            });
            ledger_header(world, "GENERATE NEW WORLD", p);
            spawn_input(world, "World seed", Field::Seed, "", p);
            ledger_row(world, "World Seed", "Enter a word or number, or pick a preset", p, |r| {
                spawn_nav_btn(r, "New world", Action::New, ButtonVisual { accent: true, ..default() }, p);
                spawn_debug_btn(r, "Seed 42", DebugAction::QuickSeed(42), (), default(), p);
                spawn_debug_btn(r, "Seed 0", DebugAction::QuickSeed(0), (), default(), p);
            });
            ledger_header(world, "SAVE & RESTORE", p);
            spawn_input(world, "Save name", Field::Filename, "colony", p);
            ledger_row(world, "Archive Controls", "Write current strata or open saved worlds", p, |r| {
                spawn_nav_btn(r, "Save", Action::Save, default(), p);
                spawn_nav_btn(r, "Load", Action::Browse, default(), p);
                spawn_nav_btn(r, "Quit", Action::Quit, ButtonVisual { danger: true, ..default() }, p);
            });
            world.spawn((column(4), PageSection::ControlsHint)).with_children(|hint| {
                ledger_header(hint, "CONTROLS REFERENCE", p);
                hint.spawn(text_bundle(
                    "WASD / Arrows: Pan   |   Wheel: Zoom   |   PgUp / > : Rise Z   |   PgDn / < : Descend Z\nSpace: Pause         |   1 / 2 / 3: Speed   |   F5: Reload Mods",
                    12.5,
                    ThemeText::Muted,
                    FontRole::Mono,
                    p,
                ));
            });
        });
}

pub(crate) fn spawn_load_page(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((
            Node {
                display: Display::None,
                ..column(10)
            },
            PageSection::Load,
        ))
        .with_children(|load| {
            load.spawn(column(4)).with_children(|h| {
                h.spawn(text_bundle(
                    "ARCHIVED EXPEDITIONS",
                    11.0,
                    ThemeText::Accent,
                    FontRole::Mono,
                    p,
                ));
                h.spawn(text_bundle(
                    "LOAD SAVED WORLD",
                    26.0,
                    ThemeText::Primary,
                    FontRole::Display,
                    p,
                ));
            });
            ledger_header(load, "NEWEST FIRST", p);
            load.spawn((
                text_bundle(
                    "No saved worlds",
                    15.0,
                    ThemeText::Primary,
                    FontRole::Mono,
                    p,
                ),
                LoadSelectionText,
            ));
            load.spawn(row(8)).with_children(|r| {
                spawn_nav_btn(r, "Previous", Action::Previous, default(), p);
                spawn_nav_btn(r, "Next", Action::Next, default(), p);
                spawn_nav_btn(
                    r,
                    "Load selected",
                    Action::Load,
                    ButtonVisual {
                        accent: true,
                        ..default()
                    },
                    p,
                );
                spawn_nav_btn(r, "Back", Action::Back, default(), p);
            });
        });
}

#[must_use]
pub(crate) fn format_save_entry(index: usize, total: usize, path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let kb = fs::metadata(path).map_or(0, |meta| meta.len() / 1024);
    format!("{} of {} | {name} ({kb} KB)", index + 1, total)
}

pub(crate) fn list_saves(directory: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(list_saves_detailed(directory)?
        .into_iter()
        .map(|s| s.path)
        .collect())
}

pub(crate) fn list_saves_detailed(directory: &Path) -> Result<Vec<SaveSummary>, String> {
    let entries = match fs::read_dir(directory) {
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
        let entry = entry.map_err(|e| format!("Could not read a save entry. {e}"))?;
        let kind = entry
            .file_type()
            .map_err(|e| format!("Could not inspect a save entry. {e}"))?;
        let path = entry.path();
        if kind.is_file() && path.extension().is_some_and(|ext| ext == "nsave") {
            let meta = fs::metadata(&path).ok();
            let size_kb = meta.as_ref().map_or(0, |m| m.len() / 1024);
            let modified = meta.and_then(|m| m.modified().ok());
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            saves.push(SaveSummary {
                path,
                name,
                size_kb,
                modified,
            });
        }
    }
    saves.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(saves)
}
